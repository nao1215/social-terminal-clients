//! A link card for a post: the page of its first link read for an Open
//! Graph title, description and picture, as Bluesky's app makes one.
//!
//! The card is an extra. A page that cannot be read, is not HTML in UTF-8,
//! or gives nothing to show leaves the post without a card rather than
//! stopping it, and a picture that cannot be fetched or uploaded leaves the
//! card without one. Posts are sent on the thread every write shares, so
//! each request has a short time limit.

use std::io::Read;
use std::time::Duration;

use unicode_segmentation::UnicodeSegmentation;
use ureq::ResponseExt;

use crate::api::facets::{self, Target};
use crate::api::{Client, PostExternal};
use crate::media::Prepared;
use terminal_kit::media::linked::{is_local, request_uri};

/// How long the page, and then its picture, may take.
const TIMEOUT: Duration = Duration::from_secs(5);
/// How much of a page is read; the head, which holds the card, comes first.
const MAX_PAGE_BYTES: u64 = 1024 * 1024;
/// Largest picture fetched for a card.
const MAX_PICTURE_BYTES: u64 = 10 * 1024 * 1024;
/// Longest side of a card's picture once shrunk.
const THUMB_SIDE: u32 = 1000;
/// Longest title and description kept; the rest is cut and marked with an
/// ellipsis, so a page cannot make the post too large to send.
const MAX_TITLE_GRAPHEMES: usize = 300;
const MAX_DESCRIPTION_GRAPHEMES: usize = 1000;

/// The first link in `text`, as its facet links to it: a bare domain such
/// as `example.com` counts, with `https://` put in front.
fn first_link(text: &str) -> Option<String> {
    facets::detect(text)
        .into_iter()
        .filter_map(|span| match span.target {
            Target::Link(uri) => Some((span.start, uri)),
            Target::Mention(_) | Target::Tag(_) => None,
        })
        .min_by_key(|(start, _)| *start)
        .map(|(_, uri)| uri)
}

/// What the page of the first link in `text` gives a card: its address,
/// title and description, and the address of its picture when one may be
/// fetched. Nothing is uploaded; `post --dry-run` shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Page {
    pub uri: String,
    pub title: String,
    pub description: String,
    pub image: Option<String>,
    /// Whether the page is on the user's own network, so that its picture
    /// may be too.
    local: bool,
}

/// The card the first link in `text` would get, read from its page; `None`
/// when there is no link or its page gives no card.
pub(crate) fn read(text: &str) -> Option<Page> {
    let uri = first_link(text)?;
    let agent = crate::api::agent();
    let (html, base) = page(&agent, &uri)?;
    let found = crate::og::parse(&html, &base);
    if found.charset.as_deref().is_some_and(|c| !is_utf8(c)) || found.is_empty() {
        return None;
    }
    // A page on the web may name a picture on the user's own network; that
    // is not fetched and published, unless the link itself is there.
    let local = reach(&uri, &base)?;
    let image = found.image.filter(|src| local || !is_local(src));
    Some(Page {
        title: shorten(&found.title, MAX_TITLE_GRAPHEMES),
        description: shorten(&found.description, MAX_DESCRIPTION_GRAPHEMES),
        uri,
        image,
        local,
    })
}

/// The card for the first link in `text`, its picture uploaded as the
/// account `client` is logged in to; `None` when there is no link or its
/// page gives no card.
pub(crate) fn fetch(client: &Client, text: &str) -> Option<PostExternal> {
    let p = read(text)?;
    let agent = crate::api::agent();
    let thumb = p
        .image
        .as_deref()
        .and_then(|src| picture(&agent, src, p.local))
        .and_then(|pic| client.upload_blob(&pic.bytes, pic.mime).ok());
    Some(PostExternal {
        uri: p.uri,
        title: p.title,
        description: p.description,
        thumb,
    })
}

/// The start of the HTML page at `uri` and the address it came from after
/// any redirect, which its relative picture address is read against.
fn page(agent: &ureq::Agent, uri: &str) -> Option<(String, String)> {
    let mut resp = agent
        .get(request_uri(uri).as_ref())
        .config()
        .timeout_global(Some(TIMEOUT))
        .build()
        .header("Accept", "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1")
        .call()
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    // A link straight to a picture or a download is not read at all.
    if let Some(kind) = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
    {
        let kind = kind.to_ascii_lowercase();
        if !kind.contains("html") || crate::og::charset_of(&kind).is_some_and(|c| !is_utf8(&c)) {
            return None;
        }
    }
    let base = resp.get_uri().to_string();
    let mut bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .take(MAX_PAGE_BYTES)
        .read_to_end(&mut bytes)
        .ok()?;
    Some((utf8_start(&bytes)?, base))
}

/// The page as text when its head, which holds the card, is UTF-8; a stray
/// byte in the body does not matter. Reading stopped at the limit may have
/// cut the last character, which is dropped. Text in another encoding would
/// show garbled on the card, so it gives none.
fn utf8_start(bytes: &[u8]) -> Option<String> {
    let head = ["</head", "<body"]
        .iter()
        .filter_map(|tag| {
            bytes
                .windows(tag.len())
                .position(|w| w.eq_ignore_ascii_case(tag.as_bytes()))
        })
        .min()
        .unwrap_or(bytes.len());
    match std::str::from_utf8(&bytes[..head]) {
        Ok(_) => Some(String::from_utf8_lossy(bytes).into_owned()),
        Err(e) if e.error_len().is_none() && head == bytes.len() => {
            Some(String::from_utf8_lossy(&bytes[..e.valid_up_to()]).into_owned())
        }
        Err(_) => None,
    }
}

/// Whether the page a link was read from is on the user's own network,
/// given the link and the address it ended at after any redirect; `None`
/// when the card must not be made from it.
fn reach(uri: &str, base: &str) -> Option<bool> {
    let local = is_local(uri);
    // A link to the web that ended on the user's own network: its page is
    // theirs, not the one the link names, and is not published.
    if !local && is_local(base) {
        return None;
    }
    Some(local)
}

/// Whether text in `charset` reads as UTF-8: ASCII is a part of it.
fn is_utf8(charset: &str) -> bool {
    matches!(charset, "utf-8" | "utf8" | "us-ascii" | "ascii")
}

/// The picture at `src`, shrunk for a card; not one a redirect took onto
/// the user's own network when the page is not there.
fn picture(agent: &ureq::Agent, src: &str, page_local: bool) -> Option<Prepared> {
    let mut resp = agent
        .get(request_uri(src).as_ref())
        .config()
        .timeout_global(Some(TIMEOUT))
        .build()
        .call()
        .ok()?;
    if !resp.status().is_success() || (!page_local && is_local(&resp.get_uri().to_string())) {
        return None;
    }
    let bytes = resp
        .body_mut()
        .with_config()
        .limit(MAX_PICTURE_BYTES)
        .read_to_vec()
        .ok()?;
    crate::media::prepare_bytes(&bytes, THUMB_SIDE)
}

/// `text` cut to `max` characters as people count them, an ellipsis
/// marking the cut.
fn shorten(text: &str, max: usize) -> String {
    if text.graphemes(true).nth(max).is_none() {
        return text.to_string();
    }
    let mut cut: String = text.graphemes(true).take(max.saturating_sub(1)).collect();
    cut.push('…');
    cut
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_link_is_the_one_written_first() {
        assert_eq!(first_link("no link #tag @alice.test"), None);
        assert_eq!(
            first_link("見て example.com/a と https://b.test/x"),
            Some("https://example.com/a".into())
        );
        // A link glued after a tag is found after the tag, yet still first.
        assert_eq!(
            first_link("#tag(https://a.test) https://b.test"),
            Some("https://a.test".into())
        );
        assert_eq!(
            first_link("Title\nhttps://debimate.jp/notes/x/"),
            Some("https://debimate.jp/notes/x/".into())
        );
    }

    #[test]
    fn only_a_utf8_head_is_read_and_a_cut_last_character_dropped() {
        assert_eq!(utf8_start("日本".as_bytes()).as_deref(), Some("日本"));
        assert_eq!(utf8_start(&"日本".as_bytes()[..5]).as_deref(), Some("日"));
        // Shift_JIS for 日本: in the head it gives no text; in the body only,
        // the head is still read.
        let sjis = [0x93, 0xfa, 0x96, 0x7b];
        assert_eq!(utf8_start(&sjis), None);
        let body_only = [b"<head><title>t</title></HEAD><body>".as_slice(), &sjis].concat();
        assert!(utf8_start(&body_only).is_some_and(|t| t.starts_with("<head><title>t</title>")));
        let cut_in_head = [&"日".as_bytes()[..2], b"</head>"].concat();
        assert_eq!(utf8_start(&cut_in_head), None);
        assert!(is_utf8("utf-8") && is_utf8("us-ascii") && !is_utf8("shift_jis"));
    }

    // A link to a page on the web that a redirect takes onto the user's
    // own network would publish that network's page in the card: it gives
    // none. A link the user wrote to their own network still gives one.
    #[rstest::rstest]
    #[case("http://8.8.8.8/a", "http://8.8.8.8/b", Some(false))]
    #[case("http://8.8.8.8/a", "http://192.168.1.1/", None)]
    #[case("http://8.8.8.8/a", "http://127.0.0.1:8080/", None)]
    #[case("http://8.8.8.8/a", "http://[::ffff:10.0.0.1]/", None)]
    #[case("http://192.168.1.1/a", "http://192.168.1.1/b", Some(true))]
    #[case("http://192.168.1.1/a", "http://8.8.8.8/b", Some(true))]
    fn a_redirect_onto_the_users_own_network_gives_no_card(
        #[case] uri: &str,
        #[case] base: &str,
        #[case] want: Option<bool>,
    ) {
        assert_eq!(reach(uri, base), want);
    }

    /// A server on loopback that answers like a strict one: 400 to a request
    /// line holding anything but ASCII, else `body` as `kind`. It answers
    /// one request and gives back its request line.
    fn strict_server(
        kind: &'static str,
        body: Vec<u8>,
    ) -> (String, std::thread::JoinHandle<Vec<u8>>) {
        use std::io::{BufRead, BufReader, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let served = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut line = Vec::new();
            reader.read_until(b'\n', &mut line).unwrap();
            let mut header = Vec::new();
            while reader.read_until(b'\n', &mut header).unwrap() > 2 {
                header.clear();
            }
            if line.is_ascii() {
                let head = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(head.as_bytes()).unwrap();
                stream.write_all(&body).unwrap();
            } else {
                stream
                    .write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                    .unwrap();
            }
            line
        });
        (base, served)
    }

    #[test]
    fn a_page_and_a_picture_named_in_japanese_are_asked_for_percent_encoded() {
        let agent = crate::api::agent();
        let html = r#"<head><meta property="og:title" content="アプリ層"></head>"#;
        let (base, served) = strict_server("text/html; charset=utf-8", html.into());
        let got = page(&agent, &format!("{base}/ja/アプリ層👍🏽/"));
        let line = String::from_utf8_lossy(&served.join().unwrap()).into_owned();
        assert!(
            line.starts_with(
                "GET /ja/%E3%82%A2%E3%83%97%E3%83%AA%E5%B1%A4%F0%9F%91%8D%F0%9F%8F%BD/ "
            ),
            "{line}"
        );
        let (got, _) = got.expect("the page is read");
        assert_eq!(crate::og::parse(&got, &base).title, "アプリ層");

        let photo = include_bytes!("../e2e/atago/testdata/photo.png").to_vec();
        let (base, served) = strict_server("image/png", photo);
        let got = picture(&agent, &format!("{base}/写真.png"), true);
        let line = String::from_utf8_lossy(&served.join().unwrap()).into_owned();
        assert!(line.starts_with("GET /%E5%86%99%E7%9C%9F.png "), "{line}");
        assert!(got.is_some());
    }

    #[test]
    fn a_long_title_or_description_is_cut_at_a_whole_character() {
        let family = "👨‍👩‍👧‍👦";
        assert_eq!(shorten("short", 5), "short");
        assert_eq!(shorten("short", 3), "sh…");
        let exact = family.repeat(MAX_TITLE_GRAPHEMES);
        assert_eq!(shorten(&exact, MAX_TITLE_GRAPHEMES), exact);
        let long = shorten(&family.repeat(MAX_TITLE_GRAPHEMES + 1), MAX_TITLE_GRAPHEMES);
        assert_eq!(long.graphemes(true).count(), MAX_TITLE_GRAPHEMES);
        assert!(long.ends_with(&format!("{family}…")));
    }
}
