//! Bounded background arrivals. Only an explicit load changes the visible list.
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Condvar, Mutex, MutexGuard},
    time::Duration,
};

/// Maximum number of held entries per open timeline.
pub const CAP: usize = 200;

/// Arrivals in newest-first order, independent of selection and scroll state.
#[derive(Debug, Clone, PartialEq)]
pub struct Buffer<T> {
    entries: Vec<(String, String, T)>,
    overflow: bool,
}
impl<T> Default for Buffer<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            overflow: false,
        }
    }
}
impl<T> Buffer<T> {
    /// Insert an unseen entry, retaining at most the newest `CAP` entries.
    pub(crate) fn offer(&mut self, id: String, order: String, item: T, shown: &HashSet<String>) {
        if shown.contains(&id) || self.entries.iter().any(|e| e.0 == id) {
            return;
        }
        self.entries.push((id, order, item));
        self.entries
            .sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
        if self.entries.len() > CAP {
            self.entries.truncate(CAP);
            self.overflow = true;
        }
    }
    /// Count and whether it is a lower bound.
    pub(crate) fn count(&self) -> (usize, bool) {
        (self.entries.len(), self.overflow)
    }
    /// Discard arrivals without touching the visible list.
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.overflow = false;
    }
    /// Insert arrivals and select the newest. Overflow leaves the list intact
    /// and returns false, asking the caller to refetch its first page instead.
    pub fn load(
        &mut self,
        shown: &mut Vec<T>,
        selected: &mut usize,
        offset: &mut usize,
        key: fn(&T) -> String,
    ) -> bool {
        if self.overflow {
            self.clear();
            return false;
        }
        if self.entries.is_empty() {
            return true;
        }
        let ids: HashSet<_> = self.entries.iter().map(|e| e.0.clone()).collect();
        shown.retain(|item| !ids.contains(&key(item)));
        let mut items: Vec<_> = self.entries.drain(..).map(|e| e.2).collect();
        items.append(shown);
        *shown = items;
        *selected = 0;
        *offset = 0;
        true
    }
}

struct State<T> {
    pending: Buffer<T>,
    shown: HashSet<String>,
    floor: String,
    reason: Option<String>,
    revision: u64,
    stopped: bool,
}
struct Shared<T> {
    state: Mutex<State<T>>,
    wake: Condvar,
}
impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
/// A producer that wakes promptly on cancellation and holds bounded arrivals.
pub struct Sink<T>(Arc<Shared<T>>);
impl<T> Clone for Sink<T> {
    fn clone(&self) -> Self {
        Self(Arc::clone(&self.0))
    }
}
impl<T> Sink<T> {
    /// Stop waiting when the column closes, settings disable checks, or the app exits.
    pub fn wait(&self, duration: Duration) -> bool {
        let state = self.0.lock();
        let (state, _) = self
            .0
            .wake
            .wait_timeout_while(state, duration, |s| !s.stopped)
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        !state.stopped
    }
    /// Whether the owning column still exists.
    pub fn active(&self) -> bool {
        !self.0.lock().stopped
    }
    /// Announce a batch after the client has applied moderation filters.
    pub fn offer(&self, items: Vec<T>, key: fn(&T) -> String, order: fn(&T) -> String) {
        let mut state = self.0.lock();
        if state.stopped {
            return;
        }
        let State {
            pending,
            shown,
            floor,
            ..
        } = &mut *state;
        for item in items {
            let sort = order(&item);
            if sort >= *floor {
                pending.offer(key(&item), sort, item, shown);
            }
        }
        state.reason = None;
        state.revision += 1;
    }
    /// Remove held entries when moderation changes while a stream is open.
    pub fn retain(&self, keep: impl Fn(&T) -> bool) {
        let mut state = self.0.lock();
        state.pending.entries.retain(|e| keep(&e.2));
        state.revision += 1;
    }
    /// Report a quiet, bounded status message instead of opening an error screen.
    pub fn paused(&self, reason: &str) {
        let mut state = self.0.lock();
        state.reason = Some(crate::text::drawable(reason).chars().take(160).collect());
        state.revision += 1;
    }
}
struct Lease<T>(Sink<T>);
impl<T> Drop for Lease<T> {
    fn drop(&mut self) {
        self.0.0.lock().stopped = true;
        self.0.0.wake.notify_all();
    }
}
struct Watch<T> {
    sink: Sink<T>,
    revision: u64,
    lease: Arc<Lease<T>>,
}
impl<T> Clone for Watch<T> {
    fn clone(&self) -> Self {
        Self {
            sink: self.sink.clone(),
            revision: self.revision,
            lease: Arc::clone(&self.lease),
        }
    }
}
/// Background tasks scoped to open sources, keyed by account and column identity.
pub struct Updates<T> {
    watches: HashMap<String, Watch<T>>,
}
impl<T> Clone for Updates<T> {
    fn clone(&self) -> Self {
        Self {
            watches: self.watches.clone(),
        }
    }
}
impl<T> std::fmt::Debug for Updates<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Updates")
            .field("sources", &self.watches.len())
            .finish()
    }
}
impl<T> Default for Updates<T> {
    fn default() -> Self {
        Self {
            watches: HashMap::new(),
        }
    }
}
impl<T: Send + 'static> Updates<T> {
    /// Cancel sources no longer open. Account identity belongs in each key.
    pub fn retain(&mut self, ids: &[String]) {
        self.watches.retain(|id, _| ids.contains(id));
    }
    /// Start a producer once and update its deduplication set on subsequent frames.
    pub fn ensure(
        &mut self,
        id: String,
        shown: &[T],
        key: fn(&T) -> String,
        order: fn(&T) -> String,
        run: impl FnOnce(Sink<T>) + Send + 'static,
    ) {
        let ids = shown.iter().map(key).collect();
        if let Some(watch) = self.watches.get(&id) {
            let mut state = watch.sink.0.lock();
            state.shown = ids;
            if let Some(floor) = shown.iter().map(order).max() {
                state.floor = state.floor.clone().max(floor);
            }
            let State { pending, shown, .. } = &mut *state;
            pending.entries.retain(|e| !shown.contains(&e.0));
            return;
        }
        let sink = Sink(Arc::new(Shared {
            state: Mutex::new(State {
                pending: Buffer::default(),
                shown: ids,
                floor: shown.iter().map(order).max().unwrap_or_default(),
                reason: None,
                revision: 0,
                stopped: false,
            }),
            wake: Condvar::new(),
        }));
        let send = sink.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("new-posts".into())
            .spawn(move || run(send))
        {
            sink.paused(&e.to_string());
        }
        self.watches.insert(
            id,
            Watch {
                lease: Arc::new(Lease(sink.clone())),
                sink,
                revision: 0,
            },
        );
    }
    /// Whether arrivals or a pause reason changed since the last frame.
    pub fn changed(&mut self) -> bool {
        let mut changed = false;
        for watch in self.watches.values_mut() {
            let revision = watch.sink.0.lock().revision;
            changed |= watch.revision != revision;
            watch.revision = revision;
        }
        changed
    }
    /// Read the pill's count for one source.
    pub fn count(&self, id: &str) -> (usize, bool) {
        self.watches
            .get(id)
            .map(|w| w.sink.0.lock().pending.count())
            .unwrap_or_default()
    }
    /// Read a quiet failure reason for one source.
    pub fn reason(&self, id: &str) -> Option<String> {
        self.watches
            .get(id)
            .and_then(|w| w.sink.0.lock().reason.clone())
    }
    /// Apply a local moderation change to every held source.
    pub fn retain_items(&self, keep: impl Fn(&T) -> bool) {
        for watch in self.watches.values() {
            watch.sink.retain(&keep);
        }
    }
    /// Take a source's pending entries for an explicit load.
    pub fn take(&mut self, id: &str) -> Buffer<T> {
        self.watches
            .get(id)
            .map(|w| std::mem::take(&mut w.sink.0.lock().pending))
            .unwrap_or_default()
    }
}
/// Polling interval. The short test override applies only to loopback fixtures.
pub fn interval(origin: &str) -> Duration {
    if (origin.starts_with("http://127.0.0.1:") || origin.starts_with("ws://127.0.0.1:"))
        && let Ok(value) = std::env::var("STC_TEST_NEW_POSTS_MS")
        && let Ok(ms) = value.parse::<u64>()
    {
        return Duration::from_millis(ms.max(50));
    }
    Duration::from_secs(60)
}
/// Fetch through the previous top entry, avoiding gaps after a busy interval.
/// The scan is bounded and an over-cap result makes loading refetch the top.
pub fn catch_up<T>(
    sink: &Sink<T>,
    mut fetch: impl FnMut(Option<&str>) -> Result<(Vec<T>, Option<String>), String>,
    key: fn(&T) -> String,
    order: fn(&T) -> String,
) -> Result<Vec<T>, String> {
    let mut cursor = None;
    let mut seen_cursors = HashSet::new();
    let mut entries = Vec::new();
    let mut ids = HashSet::new();
    for _ in 0..100 {
        if !sink.active() {
            break;
        }
        let (items, next) = fetch(cursor.as_deref())?;
        let reached = {
            let state = sink.0.lock();
            items
                .iter()
                .any(|p| state.shown.contains(&key(p)) || order(p) < state.floor)
        };
        for item in items {
            if ids.insert(key(&item)) {
                entries.push(item);
            }
        }
        if reached || entries.len() > CAP || next.is_none() {
            break;
        }
        if !seen_cursors.insert(next.clone()) {
            return Err("timeline cursor did not advance".into());
        }
        cursor = next;
    }
    Ok(entries)
}

/// Run cancellable polling with bounded exponential backoff after failures.
pub fn poll<T: Send + 'static>(
    sink: Sink<T>,
    interval: Duration,
    mut fetch: impl FnMut() -> Result<Vec<T>, String>,
    key: fn(&T) -> String,
    order: fn(&T) -> String,
) {
    let mut delay = interval;
    while sink.wait(delay) {
        match fetch() {
            Ok(items) => {
                sink.offer(items, key, order);
                delay = interval;
            }
            Err(why) => {
                sink.paused(&why);
                delay = (delay * 2).min(Duration::from_secs(900));
            }
        }
    }
}

/// Read a cancellable WebSocket subscription, including messages after EOSE.
/// The caller owns protocol parsing and reconnect policy. Socket timeouts let
/// shutdown proceed even when a healthy server has nothing new to send.
pub fn websocket<T>(
    sink: &Sink<T>,
    url: &str,
    bearer: Option<&str>,
    subscribe: &[String],
    ready: impl FnOnce() -> Result<(), String>,
    mut receive: impl FnMut(&str) -> Result<(), String>,
) -> Result<(), String> {
    use tungstenite::{Message, client::IntoClientRequest, stream::MaybeTlsStream};
    let mut request = url
        .into_client_request()
        .map_err(|_why| "invalid stream endpoint".to_owned())?;
    // A header keeps the token out of URLs that proxies and servers log.
    if let Some(token) = bearer {
        let value = format!("Bearer {token}")
            .parse()
            .map_err(|_why| "invalid stream token".to_owned())?;
        request.headers_mut().insert("Authorization", value);
    }
    if !sink.active() {
        return Ok(());
    }
    let mut socket = connect(request, CONNECT, HANDSHAKE)?;
    let tcp = match socket.get_mut() {
        MaybeTlsStream::Plain(tcp) => tcp,
        MaybeTlsStream::Rustls(tls) => &mut tls.sock,
        _ => return Err("unsupported streaming transport".into()),
    };
    tcp.set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(Duration::from_secs(2)))
        .map_err(|e| e.to_string())?;
    for text in subscribe {
        socket
            .send(Message::Text(text.clone().into()))
            .map_err(|_why| "stream subscription failed".to_owned())?;
    }
    ready()?;
    while sink.active() {
        match socket.read() {
            Ok(Message::Text(text)) => receive(&text)?,
            Ok(Message::Close(_)) => return Err("stream closed".into()),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e))
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(_) => return Err("stream disconnected".into()),
        }
    }
    let _closed = socket.close(None);
    Ok(())
}

/// The longest one address may take to accept the connection.
const CONNECT: Duration = Duration::from_secs(10);
/// The longest the TLS and WebSocket handshakes may wait on the server.
const HANDSHAKE: Duration = Duration::from_secs(10);

type Socket = tungstenite::WebSocket<tungstenite::stream::MaybeTlsStream<std::net::TcpStream>>;

/// Open the socket with each wait bounded, so a source closed while its
/// server does not answer ends within the timeouts rather than never. Name
/// resolution is left to the system, as the HTTP requests leave it.
fn connect(
    request: tungstenite::handshake::client::Request,
    connect: Duration,
    handshake: Duration,
) -> Result<Socket, String> {
    use std::net::{TcpStream, ToSocketAddrs};
    let unavailable = |_why| "stream connection unavailable".to_owned();
    let uri = request.uri();
    let host = uri
        .host()
        .ok_or_else(|| "invalid stream endpoint".to_owned())?
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_owned();
    let port = uri
        .port_u16()
        .unwrap_or(if uri.scheme_str() == Some("wss") {
            443
        } else {
            80
        });
    let tcp = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(unavailable)?
        .find_map(|addr| TcpStream::connect_timeout(&addr, connect).ok())
        .ok_or_else(|| "stream connection unavailable".to_owned())?;
    tcp.set_read_timeout(Some(handshake)).map_err(unavailable)?;
    tcp.set_write_timeout(Some(handshake))
        .map_err(unavailable)?;
    let config = tungstenite::protocol::WebSocketConfig::default()
        .max_message_size(Some(2 * 1024 * 1024))
        .max_frame_size(Some(2 * 1024 * 1024));
    tungstenite::client_tls_with_config(request, tcp, Some(config), None)
        .map(|(socket, _)| socket)
        .map_err(|_why| "stream connection unavailable".to_owned())
}

/// Build a WebSocket URL with encoded subscription parameters.
pub fn stream_url(origin: &str, path: &str, query: &[(&str, &str)]) -> Result<String, String> {
    let mut url = url::Url::parse(origin).map_err(|_why| "invalid stream endpoint".to_owned())?;
    let scheme = match url.scheme() {
        "https" | "wss" => "wss",
        "http" | "ws" => "ws",
        _ => return Err("invalid stream scheme".into()),
    };
    url.set_scheme(scheme)
        .map_err(|()| "invalid stream scheme".to_owned())?;
    url.set_path(path);
    url.set_query(None);
    url.query_pairs_mut().extend_pairs(query.iter().copied());
    Ok(url.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    // A server that accepts and then says nothing held the stream thread in
    // the handshake for as long as the socket stayed open.
    #[test]
    fn a_server_that_never_answers_the_handshake_ends_within_the_timeout() {
        use tungstenite::client::IntoClientRequest;
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}/stream", listener.local_addr().unwrap());
        let held = std::thread::spawn(move || listener.accept().map(|(conn, _)| conn));
        let started = std::time::Instant::now();
        let request = url.as_str().into_client_request().unwrap();
        let result = connect(request, Duration::from_secs(1), Duration::from_millis(200));
        assert_eq!(
            result.err().as_deref(),
            Some("stream connection unavailable")
        );
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "{:?}",
            started.elapsed()
        );
        drop(held.join());
    }
    #[test]
    fn closing_a_source_cancels_its_wait_without_a_network_or_draw_thread_join() {
        let mut updates = Updates::default();
        let (send, receive) = std::sync::mpsc::channel();
        updates.ensure(
            "home".into(),
            &[1usize],
            usize::to_string,
            usize::to_string,
            move |sink| send.send(sink).unwrap(),
        );
        let sink = receive.recv_timeout(Duration::from_secs(2)).unwrap();
        drop(updates.clone());
        assert!(sink.active());
        sink.offer(vec![2], usize::to_string, usize::to_string);
        assert!(updates.changed());
        assert_eq!(updates.count("home"), (1, false));
        updates.retain(&[]);
        assert!(!sink.wait(Duration::from_secs(30)));
        assert_eq!(updates.count("home"), (0, false));
    }
    #[test]
    fn polling_reads_to_the_old_top_and_overflow_remains_bounded() {
        let mut updates = Updates::default();
        let (send, receive) = std::sync::mpsc::channel();
        let order = |n: &usize| format!("{n:05}");
        updates.ensure(
            "home".into(),
            &[1usize],
            usize::to_string,
            order,
            move |sink| send.send(sink).unwrap(),
        );
        let sink = receive.recv_timeout(Duration::from_secs(2)).unwrap();
        let mut requests = 0;
        let items = catch_up(
            &sink,
            |cursor| {
                requests += 1;
                let top = cursor.map(|c| c.parse::<usize>().unwrap()).unwrap_or(205);
                let bottom = top.saturating_sub(30).max(1);
                Ok((
                    (bottom..=top).rev().collect(),
                    (bottom > 1).then(|| (bottom - 1).to_string()),
                ))
            },
            usize::to_string,
            order,
        )
        .unwrap();
        assert!(requests > 1);
        sink.offer(items, usize::to_string, order);
        assert_eq!(updates.count("home"), (CAP, true));
    }

    #[test]
    fn arrivals_do_not_move_selection_until_loaded_and_are_deduplicated_and_ordered() {
        let mut list = vec![3usize, 2, 1];
        let (mut selected, mut offset) = (2, 1);
        let shown = list.iter().map(usize::to_string).collect();
        let mut buffer = Buffer::default();
        for n in [4, 3, 5, 4] {
            buffer.offer(n.to_string(), format!("{n:03}"), n, &shown);
        }
        assert_eq!(buffer.count(), (2, false));
        assert_eq!((&list, selected, offset), (&vec![3, 2, 1], 2, 1));
        assert!(buffer.load(&mut list, &mut selected, &mut offset, usize::to_string));
        assert_eq!((list, selected, offset), (vec![5, 4, 3, 2, 1], 0, 0));
        assert_eq!(buffer.count(), (0, false));
    }
    #[test]
    fn overflow_requires_a_refetch_and_never_inserts_a_gap() {
        let mut b = Buffer::default();
        for n in 0..=CAP {
            b.offer(n.to_string(), format!("{n:03}"), n, &HashSet::new());
        }
        assert_eq!(b.count(), (CAP, true));
        let mut list = vec![999];
        assert!(!b.load(&mut list, &mut 0, &mut 0, usize::to_string));
        assert_eq!(list, [999]);
        assert_eq!(b.count(), (0, false));
    }
}
