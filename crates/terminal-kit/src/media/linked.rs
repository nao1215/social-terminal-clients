//! Saving what a post links to, when the link is the file itself.

use std::net::IpAddr;
use std::path::Path;

use crate::download::SavedFile;

/// Redirects followed before a link is given up.
const MAX_HOPS: usize = 5;

/// What a link led to.
#[derive(Debug)]
enum Linked {
    /// A picture or a video, saved.
    Saved {
        /// The saved file.
        file: SavedFile,
        /// `image` or `video`.
        kind: &'static str,
    },
    /// Anything else: the link is kept, not saved.
    Kept(Kept),
}

/// Why a link was kept rather than saved.
#[derive(Debug)]
enum Kept {
    /// It is a web page or another kind of file.
    Page,
    /// It, or a redirect on the way, is on the user's own network.
    Local,
    /// It is larger than the limit.
    TooLarge,
    /// It could not be read or saved.
    Failed(String),
}

impl Kept {
    /// A short machine-readable reason: `page`, `local`, `too-large` or
    /// `failed`.
    fn reason(&self) -> &'static str {
        match self {
            Kept::Page => "page",
            Kept::Local => "local",
            Kept::TooLarge => "too-large",
            Kept::Failed(_) => "failed",
        }
    }
}

impl std::fmt::Display for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Kept::Page => f.write_str("not a picture or a video"),
            Kept::Local => f.write_str("on your own network"),
            Kept::TooLarge => f.write_str("larger than the limit"),
            Kept::Failed(why) => f.write_str(why),
        }
    }
}

/// What one link of a post led to, as `download` reports it.
#[derive(Debug)]
pub struct Outcome {
    /// The link as the post gives it.
    url: String,
    /// Whether it is the picture of the post's link card.
    card: bool,
    /// What it led to.
    linked: Linked,
}

impl Outcome {
    /// The saved file, if the link was saved.
    fn path(&self) -> Option<&Path> {
        match &self.linked {
            Linked::Saved { file, .. } => Some(&file.path),
            Linked::Kept(_) => None,
        }
    }

    /// What `download` prints for it: its JSON line with `--json`, else the
    /// path of a saved file. A link kept is printed only as JSON, so the
    /// text output stays one path per line.
    pub fn line(&self, post_id: &str, json: bool) -> Option<String> {
        if json {
            Some(format!("{}\n", self.json(post_id)))
        } else {
            self.path().map(|p| format!("{}\n", p.display()))
        }
    }

    /// The line `download --json` prints for it.
    pub fn json(&self, post_id: &str) -> serde_json::Value {
        let shown = if self.card { "card" } else { "link" };
        match &self.linked {
            Linked::Saved { file, kind } => serde_json::json!({
                "postId": post_id,
                "type": if self.card { shown } else { kind },
                "url": self.url,
                "path": file.path,
                "existing": file.existing,
            }),
            Linked::Kept(kept) => serde_json::json!({
                "postId": post_id,
                "type": shown,
                "url": self.url,
                "reason": kept.reason(),
            }),
        }
    }
}

/// Save the picture of a post's link card as `<stem>-card.<ext>` and every
/// picture or video its links point to as `<stem>-link<n>.<ext>`, `n`
/// counting the links from 1.
pub fn save_post_links(
    dir: &Path,
    stem: &str,
    card: Option<&str>,
    links: &[String],
    limit: u64,
) -> Vec<Outcome> {
    save_post_links_with(dir, stem, card, links, limit, &is_local)
}

fn save_post_links_with(
    dir: &Path,
    stem: &str,
    card: Option<&str>,
    links: &[String],
    limit: u64,
    local: &dyn Fn(&str) -> bool,
) -> Vec<Outcome> {
    let card = card.map(|url| (format!("{stem}-card"), url, true));
    let links = links
        .iter()
        .enumerate()
        .map(|(i, url)| (format!("{stem}-link{}", i + 1), url.as_str(), false));
    card.into_iter()
        .chain(links)
        .map(|(name, url, card)| Outcome {
            url: url.to_owned(),
            card,
            linked: save_linked(dir, &name, url, limit, local),
        })
        .collect()
}

/// Save the picture or video at `url` in `dir` as `<stem>.<ext>`, at most
/// `limit` bytes of it. Anything else is kept as a link: a web page, a site
/// that plays a video in its own page, a file too large, or an address on
/// the user's own network, which a post someone else wrote must not make
/// this machine ask for. Only the headers of a page are read.
// The address check is passed in so tests can serve the web from loopback.
fn save_linked(
    dir: &Path,
    stem: &str,
    url: &str,
    limit: u64,
    local: &dyn Fn(&str) -> bool,
) -> Linked {
    match fetch(url, limit, local) {
        Ok((mut response, kind)) => {
            let served = response
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            if let Err(e) = std::fs::create_dir_all(dir) {
                return Linked::Kept(Kept::Failed(format!(
                    "cannot create {}: {e}",
                    dir.display()
                )));
            }
            let mut body = response.body_mut().with_config().limit(limit + 1).reader();
            match crate::download::save_download(
                dir,
                stem,
                &mut body,
                limit,
                served.as_deref(),
                None,
            ) {
                Ok(file) => Linked::Saved { file, kind },
                Err(crate::download::FileError::Failed {
                    cause: crate::download::CopyError::Limit(_),
                    ..
                }) => Linked::Kept(Kept::TooLarge),
                Err(e) => Linked::Kept(Kept::Failed(format!("cannot save {url}: {e:?}"))),
            }
        }
        Err(kept) => Linked::Kept(kept),
    }
}

/// The response for `url` when it is a picture or a video, following
/// redirects one at a time so that each address is checked before it is
/// asked for.
fn fetch(
    url: &str,
    limit: u64,
    local: &dyn Fn(&str) -> bool,
) -> Result<(ureq::http::Response<ureq::Body>, &'static str), Kept> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .http_status_as_error(false)
        .max_redirects(0)
        .timeout_connect(Some(std::time::Duration::from_secs(10)))
        .timeout_global(Some(crate::download::DOWNLOAD_TIMEOUT))
        .user_agent("terminal-kit")
        .build()
        .into();
    let mut at = web_address(url)?;
    for _ in 0..=MAX_HOPS {
        if local(at.as_str()) {
            return Err(Kept::Local);
        }
        let response = agent
            .get(request_uri(at.as_str()).as_ref())
            .call()
            .map_err(|e| Kept::Failed(format!("cannot read {at}: {e}")))?;
        let status = response.status();
        if status.is_redirection() {
            let next = response
                .headers()
                .get("location")
                .and_then(|v| v.to_str().ok())
                .and_then(|to| at.join(to).ok())
                .ok_or_else(|| Kept::Failed(format!("{at} redirects nowhere")))?;
            at = web_address(next.as_str())?;
            continue;
        }
        if !status.is_success() {
            return Err(Kept::Failed(format!(
                "cannot read {at}: HTTP {}",
                status.as_u16()
            )));
        }
        let header = |name: &str| {
            response
                .headers()
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned)
        };
        let mime = header("content-type")
            .unwrap_or_default()
            .to_ascii_lowercase();
        let kind = match mime.split('/').next().map(str::trim) {
            Some("image") => "image",
            Some("video") => "video",
            _ => return Err(Kept::Page),
        };
        if header("content-length")
            .and_then(|n| n.trim().parse::<u64>().ok())
            .is_some_and(|n| n > limit)
        {
            return Err(Kept::TooLarge);
        }
        return Ok((response, kind));
    }
    Err(Kept::Failed(format!(
        "{url} redirects more than {MAX_HOPS} times"
    )))
}

/// `url` when it is an http(s) address with a host and no credentials.
fn web_address(url: &str) -> Result<url::Url, Kept> {
    url::Url::parse(url)
        .ok()
        .filter(|u| {
            matches!(u.scheme(), "http" | "https")
                && u.host_str().is_some()
                && u.username().is_empty()
                && u.password().is_none()
        })
        .ok_or_else(|| Kept::Failed(format!("{url} is not an http(s) address")))
}

/// `uri` as it goes on the request line. A link may hold text in any
/// script (a Japanese page name), and the HTTP client sends it as raw UTF-8,
/// which servers answer with 400; each byte outside printable ASCII, and
/// the few printable ones an address may not hold, is percent-encoded. An
/// escape already there stays as it is.
pub fn request_uri(uri: &str) -> std::borrow::Cow<'_, str> {
    let escaped = |b: u8| !b.is_ascii_graphic() || b"\"<>\\^`{|}".contains(&b);
    if !uri.bytes().any(escaped) {
        return std::borrow::Cow::Borrowed(uri);
    }
    let mut out = String::with_capacity(uri.len() * 3);
    for b in uri.bytes() {
        if escaped(b) {
            out.push_str(&format!("%{b:02X}"));
        } else {
            out.push(char::from(b));
        }
    }
    std::borrow::Cow::Owned(out)
}

/// Whether `url` names a host on this machine or its own network: a
/// loopback, private, link-local, carrier-grade NAT, broadcast or
/// unspecified address, or a name that resolves to one.
pub fn is_local(url: &str) -> bool {
    let Ok(uri) = url.parse::<ureq::http::Uri>() else {
        return false;
    };
    let Some(host) = uri.host() else {
        return false;
    };
    let host = host.trim_start_matches('[').trim_end_matches(']');
    if let Ok(ip) = host.parse::<IpAddr>() {
        return is_local_ip(ip);
    }
    let port = uri.port_u16().unwrap_or(80);
    std::net::ToSocketAddrs::to_socket_addrs(&(host, port))
        .is_ok_and(|mut addrs| addrs.any(|a| is_local_ip(a.ip())))
}

fn is_local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                // 100.64.0.0/10, shared by carriers and VPNs such as Tailscale.
                || (a == 100 && (b & 0xc0) == 64)
        }
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => is_local_ip(IpAddr::V4(v4)),
            None => {
                let first = v6.segments()[0];
                v6.is_loopback()
                    || v6.is_unspecified()
                    || (first & 0xfe00) == 0xfc00
                    || (first & 0xffc0) == 0xfe80
            }
        },
    }
}

#[cfg(test)]
#[cfg(feature = "test-support")]
#[path = "linked_tests.rs"]
mod tests;
