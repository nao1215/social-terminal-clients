//! Bounded, cancellable startup reads for the selected video and its neighbours.
//! No decoder or frame is created until the user selects a video.

use std::io::Read;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

mod transport;

const KEPT: usize = 3;
const URL_BYTES: usize = 8 * 1024;
const FRESH: Duration = Duration::from_secs(300);

/// Protocol-specific, bounded startup data. Implementations use `Fetch::bytes`
/// with their own byte caps and must not create a decoder.
pub trait Source: Send + Sync + Sized + 'static {
    /// Read startup data, or leave playback to stream the original resource.
    fn read(fetch: &Fetch) -> Option<Self>;
}

/// An in-flight startup ceased to be wanted. Playback must not turn its
/// eviction into a fresh, uncancellable download during a selection change.
#[derive(Debug)]
pub struct Cancelled;

/// One cancellable HTTP job, with its own connection pool.
pub struct Fetch {
    url: String,
    // A separate pool lets eviction shut down this job's sockets without
    // affecting playback or another video. Receive polling also checks the
    // flag: on Windows, shutdown alone does not wake a pending socket read.
    agent: ureq::Agent,
    cancelled: Arc<AtomicBool>,
}

impl Fetch {
    /// The originally requested video URL.
    pub fn url(&self) -> &str {
        &self.url
    }

    fn cancel(&self) {
        if !self.cancelled.swap(true, Ordering::Relaxed) {
            self.agent.clone().shutdown();
        }
    }

    /// Read at most `limit` bytes, checking cancellation between chunks.
    pub fn bytes(&self, url: &str, limit: usize) -> Option<Vec<u8>> {
        if self.cancelled.load(Ordering::Relaxed) || url.len() > URL_BYTES {
            return None;
        }
        let mut response = self.agent.get(url).call().ok()?;
        if !response.status().is_success()
            || response
                .body()
                .content_length()
                .is_some_and(|n| n > limit as u64)
        {
            return None;
        }
        let mut reader = response.body_mut().as_reader();
        // Reserve the cap once: read_to_end's geometric growth can allocate
        // twice the byte limit, even when the body is eventually rejected.
        let mut bytes = Vec::with_capacity(limit);
        let mut chunk = [0; 8192];
        loop {
            if self.cancelled.load(Ordering::Relaxed) {
                return None;
            }
            let len = reader.read(&mut chunk).ok()?;
            if len == 0 {
                return Some(bytes);
            }
            if bytes.len() + len > limit {
                return None;
            }
            bytes.extend_from_slice(&chunk[..len]);
        }
    }
}

enum Reading<T> {
    Now,
    Done(Option<Arc<T>>, Instant),
}

struct Entry<T> {
    job: Arc<Fetch>,
    reading: Reading<T>,
}

struct State<T> {
    wanted: Vec<String>,
    entries: Vec<Entry<T>>,
    closed: bool,
}

struct Shared<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

impl<T: Source> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn next(&self) -> Option<Arc<Fetch>> {
        let mut state = self.lock();
        loop {
            if state.closed {
                return None;
            }
            if state.entries.len() < KEPT
                && let Some(url) = state.wanted.iter().find(|url| {
                    !state
                        .entries
                        .iter()
                        .any(|e| e.job.url == **url && !e.job.cancelled.load(Ordering::Relaxed))
                })
            {
                let cancelled = Arc::new(AtomicBool::new(false));
                let config = ureq::Agent::config_builder()
                    .http_status_as_error(false)
                    .timeout_global(Some(Duration::from_secs(5)))
                    .timeout_resolve(Some(Duration::from_secs(2)))
                    .timeout_connect(Some(Duration::from_secs(2)))
                    .build();
                let agent = ureq::Agent::with_parts(
                    config,
                    transport::Connector::new(Arc::clone(&cancelled)),
                    ureq::unversioned::resolver::DefaultResolver::default(),
                );
                let job = Arc::new(Fetch {
                    url: url.clone(),
                    agent,
                    cancelled,
                });
                state.entries.push(Entry {
                    job: Arc::clone(&job),
                    reading: Reading::Now,
                });
                return Some(job);
            }
            state = self
                .changed
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    fn work(&self) {
        while let Some(job) = self.next() {
            let result = T::read(&job).map(Arc::new);
            let mut state = self.lock();
            if let Some(i) = state.entries.iter().position(|e| Arc::ptr_eq(&e.job, &job)) {
                if job.cancelled.load(Ordering::Relaxed) {
                    drop(result);
                    state.entries.remove(i);
                } else {
                    state.entries[i].reading = Reading::Done(result, Instant::now());
                }
            }
            self.changed.notify_all();
        }
    }
}

impl<T> Default for Shared<T> {
    fn default() -> Self {
        Self {
            state: Mutex::new(State {
                wanted: Vec::new(),
                entries: Vec::new(),
                closed: false,
            }),
            changed: Condvar::new(),
        }
    }
}

/// Three worker slots and three cached startups. Cancelled jobs retain their
/// slot until their buffers are released, even during rapid scrolling.
pub struct Cache<T: Source>(Arc<Shared<T>>);

impl<T: Source> Cache<T> {
    /// Start an isolated cache. Drop cancels outstanding reads.
    pub fn new() -> Self {
        let cache = Self(Arc::new(Shared::default()));
        let mut workers = 0;
        for _ in 0..KEPT {
            let shared = Arc::clone(&cache.0);
            if super::spawn("video-ahead", move || shared.work()).is_ok() {
                workers += 1;
            }
        }
        cache.0.lock().closed = workers == 0;
        cache
    }

    /// Keep only the first three distinct URLs, in selection priority order.
    pub fn update(&self, urls: &[String]) {
        let mut state = self.0.lock();
        let mut wanted = Vec::new();
        for url in urls {
            if url.len() <= URL_BYTES && !wanted.contains(url) {
                wanted.push(url.clone());
            }
            if wanted.len() == KEPT {
                break;
            }
        }
        state.entries.retain(|entry| {
            let fresh = match entry.reading {
                Reading::Now => true,
                Reading::Done(_, at) => at.elapsed() < FRESH,
            };
            if wanted.contains(&entry.job.url) && fresh {
                return true;
            }
            entry.job.cancel();
            // Keep a cancelled worker's slot until it releases its buffers:
            // rapid scrolling cannot accumulate detached megabyte downloads.
            matches!(entry.reading, Reading::Now)
        });
        state.wanted = wanted;
        self.0.changed.notify_all();
    }

    /// Borrow cached bytes, waiting cancellably for an outstanding request.
    pub fn get(&self, url: &str, stop: &AtomicBool) -> Result<Option<Arc<T>>, Cancelled> {
        let mut state = self.0.lock();
        if state.closed || !state.wanted.iter().any(|u| u == url) {
            return Ok(None);
        }
        loop {
            if stop.load(Ordering::Relaxed)
                || state.closed
                || !state.wanted.iter().any(|u| u == url)
            {
                return Err(Cancelled);
            }
            if let Some(entry) = state
                .entries
                .iter()
                .find(|e| e.job.url == url && !e.job.cancelled.load(Ordering::Relaxed))
                && let Reading::Done(result, _) = &entry.reading
            {
                return Ok(result.clone());
            }
            // Playback may be stopped while it waits for an in-flight
            // read-ahead. Stop does not notify this cache's condition variable.
            state = self
                .0
                .changed
                .wait_timeout(state, Duration::from_millis(20))
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
    }
}

impl<T: Source> Drop for Cache<T> {
    fn drop(&mut self) {
        let mut state = self.0.lock();
        state.closed = true;
        for entry in &state.entries {
            entry.job.cancel();
        }
        state.entries.clear();
        self.0.changed.notify_all();
    }
}

impl<T: Source> Default for Cache<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
