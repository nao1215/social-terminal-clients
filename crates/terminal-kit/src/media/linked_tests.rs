use super::*;
use crate::test_support::http::{Response, serve_http};

const PNG: &[u8] = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR";
const MP4: &[u8] = b"\0\0\0\x18ftypisom\0\0\0\0";

fn file(status: u16, kind: &str, body: &[u8]) -> Response {
    Response {
        status,
        headers: vec![("Content-Type", kind.into())],
        body: body.to_vec(),
    }
}

fn redirect(to: String) -> Response {
    Response {
        status: 302,
        headers: vec![("Location", to)],
        body: Vec::new(),
    }
}

/// Nothing counts as local: the loopback test server stands in for the web.
// unused-parameter: every address is treated alike.
fn web(_url: &str) -> bool {
    false
}

fn saved(linked: Linked) -> (SavedFile, &'static str) {
    match linked {
        Linked::Saved { file, kind } => (file, kind),
        Linked::Kept(kept) => panic!("kept: {kept:?}"),
    }
}

fn kept(linked: Linked) -> Kept {
    match linked {
        Linked::Kept(kept) => kept,
        Linked::Saved { file, .. } => panic!("saved {}", file.path.display()),
    }
}

#[rstest::rstest]
#[case("image/png", PNG, "image", "png")]
#[case("video/mp4; charset=binary", MP4, "video", "mp4")]
#[case("IMAGE/JPEG", b"\xff\xd8\xff\xe0", "image", "jpg")]
fn a_link_to_a_picture_or_video_is_saved(
    #[case] kind: &'static str,
    #[case] body: &'static [u8],
    #[case] want_kind: &str,
    #[case] ext: &str,
) {
    let server = serve_http(move |_, _| Some(file(200, kind, body))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (file, got) = saved(save_linked(
        dir.path(),
        "a-1-link1",
        &format!("{}/cat", server.url()),
        1024,
        &web,
    ));
    assert_eq!(got, want_kind);
    assert_eq!(file.path, dir.path().join(format!("a-1-link1.{ext}")));
    assert_eq!(std::fs::read(&file.path).unwrap(), body);
}

#[test]
fn a_page_is_kept_as_a_link_and_its_body_is_not_saved() {
    let server = serve_http(|_, _| Some(file(200, "text/html", b"<html></html>"))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = kept(save_linked(
        dir.path(),
        "s",
        &format!("{}/watch?v=1", server.url()),
        1024,
        &web,
    ));
    assert_eq!(got.reason(), "page");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn a_redirect_is_followed_to_the_file() {
    let server = serve_http(|request, _| {
        Some(if request.target == "/short" {
            redirect("/real.png".into())
        } else {
            file(200, "image/png", PNG)
        })
    })
    .unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (file, _) = saved(save_linked(
        dir.path(),
        "s",
        &format!("{}/short", server.url()),
        1024,
        &web,
    ));
    assert_eq!(std::fs::read(file.path).unwrap(), PNG);
    assert_eq!(server.calls().len(), 2);
}

#[test]
fn a_redirect_onto_the_users_own_network_is_not_followed() {
    let inner = serve_http(|_, _| Some(file(200, "image/png", PNG))).unwrap();
    let port = inner.url().rsplit(':').next().unwrap().to_string();
    let outer =
        serve_http(move |_, _| Some(redirect(format!("http://localhost:{port}/x.png")))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = kept(save_linked(
        dir.path(),
        "s",
        &format!("{}/x", outer.url()),
        1024,
        &|url: &str| url.contains("localhost"),
    ));
    assert_eq!(got.reason(), "local");
    assert!(inner.calls().is_empty());
}

#[test]
fn a_link_on_the_users_own_network_is_never_asked_for() {
    let server = serve_http(|_, _| Some(file(200, "image/png", PNG))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = save_post_links(
        dir.path(),
        "s",
        None,
        &[format!("{}/x.png", server.url())],
        1024,
    );
    assert_eq!(got[0].json("p")["reason"], "local");
    assert!(server.calls().is_empty());
}

#[test]
fn endless_redirects_stop() {
    let server = serve_http(|_, n| Some(redirect(format!("/{}", n + 1)))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = kept(save_linked(
        dir.path(),
        "s",
        &format!("{}/0", server.url()),
        1024,
        &web,
    ));
    assert_eq!(got.reason(), "failed");
    assert_eq!(server.calls().len(), MAX_HOPS + 1);
}

// A body that only turns out too large while streaming is cut by
// save_download, whose own tests cover it.
#[test]
fn a_file_over_the_limit_is_kept_and_nothing_is_written() {
    let server = serve_http(|_, _| Some(file(200, "video/mp4", &[0; 2048]))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = kept(save_linked(
        dir.path(),
        "s",
        &format!("{}/big.mp4", server.url()),
        1024,
        &web,
    ));
    assert_eq!(got.reason(), "too-large");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[rstest::rstest]
#[case(404)]
#[case(500)]
fn an_error_status_is_kept_as_failed(#[case] status: u16) {
    let server = serve_http(move |_, _| Some(file(status, "image/png", PNG))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = kept(save_linked(
        dir.path(),
        "s",
        &format!("{}/x.png", server.url()),
        1024,
        &web,
    ));
    assert_eq!(got.reason(), "failed");
    assert!(got.to_string().contains(&status.to_string()), "{got}");
}

#[rstest::rstest]
#[case("ftp://example.com/a.png")]
#[case("file:///etc/passwd")]
#[case("not a url")]
fn only_web_addresses_are_asked_for(#[case] url: &str) {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        kept(save_linked(dir.path(), "s", url, 1024, &web)).reason(),
        "failed"
    );
}

#[test]
fn a_link_written_in_any_script_is_asked_for_percent_encoded() {
    let server = serve_http(|_, _| Some(file(200, "image/png", PNG))).unwrap();
    let dir = tempfile::tempdir().unwrap();
    saved(save_linked(
        dir.path(),
        "s",
        &format!("{}/猫😺.png", server.url()),
        1024,
        &web,
    ));
    assert_eq!(server.calls()[0].target, "/%E7%8C%AB%F0%9F%98%BA.png");
}

// A link as people write it may hold text in any script; the request
// line holds only ASCII, and a server answers raw UTF-8 there with 400.
#[rstest::rstest]
#[case("https://debimate.jp/notes/x/", "https://debimate.jp/notes/x/")]
#[case(
    "https://debimate.jp/post/ja/2026-11-17-golangアプリ層/",
    "https://debimate.jp/post/ja/2026-11-17-golang%E3%82%A2%E3%83%97%E3%83%AA%E5%B1%A4/"
)]
#[case(
    "https://a.test/%E3%82%A2?q=日本#見出し",
    "https://a.test/%E3%82%A2?q=%E6%97%A5%E6%9C%AC#%E8%A6%8B%E5%87%BA%E3%81%97"
)]
#[case(
    "https://a.test/👨‍👩‍👧‍👦",
    "https://a.test/%F0%9F%91%A8%E2%80%8D%F0%9F%91%A9%E2%80%8D%F0%9F%91%A7%E2%80%8D%F0%9F%91%A6"
)]
#[case(
    "https://a.test/a|b{c}^d`e\\f\"g<h>",
    "https://a.test/a%7Cb%7Bc%7D%5Ed%60e%5Cf%22g%3Ch%3E"
)]
#[case("https://a.test/(a)?b=c&d=e", "https://a.test/(a)?b=c&d=e")]
fn a_link_is_requested_with_its_text_percent_encoded(#[case] link: &str, #[case] want: &str) {
    assert_eq!(request_uri(link), want);
    assert!(want.parse::<ureq::http::Uri>().is_ok(), "{want}");
}

#[rstest::rstest]
#[case("http://127.0.0.1/", true)]
#[case("http://10.1.2.3/", true)]
#[case("http://172.16.0.1/", true)]
#[case("http://192.168.1.1/", true)]
#[case("http://169.254.169.254/latest", true)]
#[case("http://100.64.0.1/", true)]
#[case("http://0.0.0.0/", true)]
#[case("http://255.255.255.255/", true)]
#[case("http://[::1]/", true)]
#[case("http://[fd00::1]/", true)]
#[case("http://[fe80::1]/", true)]
#[case("http://[::ffff:192.168.0.1]/", true)]
#[case("http://localhost:8080/", true)]
#[case("http://8.8.8.8/", false)]
#[case("http://100.128.0.1/", false)]
#[case("http://[2001:4860::8888]/", false)]
#[case("not a url", false)]
fn addresses_on_the_users_own_network_are_local(#[case] url: &str, #[case] local: bool) {
    assert_eq!(is_local(url), local, "{url}");
}

#[test]
fn a_posts_card_and_links_are_named_after_it_and_reported_in_order() {
    let server = serve_http(|request, _| {
        Some(match request.target.as_str() {
            "/thumb" => file(200, "image/jpeg", b"\xff\xd8\xff\xe0"),
            "/cat.png" => file(200, "image/png", PNG),
            _ => file(200, "text/html; charset=utf-8", b"<html></html>"),
        })
    })
    .unwrap();
    let base = server.url().to_string();
    let dir = tempfile::tempdir().unwrap();
    let links = [format!("{base}/watch"), format!("{base}/cat.png")];
    let got = save_post_links_with(
        dir.path(),
        "alice-3k",
        Some(&format!("{base}/thumb")),
        &links,
        1024,
        &web,
    );
    let lines: Vec<_> = got.iter().map(|o| o.json("3k")).collect();
    assert_eq!(
        lines,
        [
            serde_json::json!({"postId": "3k", "type": "card", "url": format!("{base}/thumb"),
                "path": dir.path().join("alice-3k-card.jpg"), "existing": false}),
            serde_json::json!({"postId": "3k", "type": "link", "url": format!("{base}/watch"),
                "reason": "page"}),
            serde_json::json!({"postId": "3k", "type": "image", "url": format!("{base}/cat.png"),
                "path": dir.path().join("alice-3k-link2.png"), "existing": false}),
        ]
    );
    let shown = |json| {
        got.iter()
            .filter_map(|o| o.line("3k", json))
            .collect::<String>()
    };
    assert_eq!(
        shown(false),
        format!(
            "{}\n{}\n",
            dir.path().join("alice-3k-card.jpg").display(),
            dir.path().join("alice-3k-link2.png").display()
        )
    );
    assert_eq!(
        shown(true),
        lines.iter().map(|l| format!("{l}\n")).collect::<String>()
    );
    assert_eq!(
        got.iter().filter_map(Outcome::path).collect::<Vec<_>>(),
        [
            dir.path().join("alice-3k-card.jpg"),
            dir.path().join("alice-3k-link2.png")
        ]
    );
}

#[test]
fn a_post_without_card_or_links_asks_for_nothing() {
    let dir = tempfile::tempdir().unwrap();
    assert!(save_post_links(dir.path(), "s", None, &[], 1024).is_empty());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}
