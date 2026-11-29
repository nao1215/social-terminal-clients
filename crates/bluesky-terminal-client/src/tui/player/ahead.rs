//! HLS-specific startup playlists and first segment; scheduling lives in terminal-kit.
use crate::hls;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, OnceLock};
use terminal_kit::media::ahead::{Cache, Cancelled, Fetch, Source};
const PLAYLIST_BYTES: usize = 32 * 1024;
const SEGMENT_BYTES: usize = 1024 * 1024;
pub(super) struct Startup {
    pub(super) media_url: String,
    pub(super) media: String,
    pub(super) first: Option<Vec<u8>>,
}

impl Source for Startup {
    fn read(fetch: &Fetch) -> Option<Self> {
        let master = String::from_utf8(fetch.bytes(fetch.url(), PLAYLIST_BYTES)?).ok()?;
        let (media_url, media) = match hls::pick_variant(&master, fetch.url()) {
            Some(url) => {
                let media = String::from_utf8(fetch.bytes(&url, PLAYLIST_BYTES)?).ok()?;
                (url, media)
            }
            None => (fetch.url().to_string(), master),
        };
        let first_url = hls::first_segment(&media, &media_url)?;
        // A large segment still gets its playlists cached; playback streams
        // that segment normally, instead of allocating it all here.
        let first = fetch.bytes(&first_url, SEGMENT_BYTES);
        Some(Startup {
            media_url,
            media,
            first,
        })
    }
}
static CACHE: OnceLock<Cache<Startup>> = OnceLock::new();

/// At most three startups, each with two 32 KiB playlists and a 1 MiB
/// segment. Cancelled jobs count against the same three slots until done.
/// Playback borrows the bytes through Arc rather than copying the cache.
pub(crate) fn read_ahead(urls: &[String]) {
    let cache = if urls.is_empty() {
        CACHE.get()
    } else {
        Some(CACHE.get_or_init(Cache::new))
    };
    if let Some(cache) = cache {
        cache.update(urls);
    }
}

pub(super) fn cached(url: &str, stop: &AtomicBool) -> Result<Option<Arc<Startup>>, Cancelled> {
    match CACHE.get() {
        Some(cache) => cache.get(url, stop),
        None => Ok(None),
    }
}

/// Cancel background work on every way out of the TUI, including I/O errors.
pub(crate) struct AheadSession;

impl Drop for AheadSession {
    fn drop(&mut self) {
        read_ahead(&[]);
    }
}
