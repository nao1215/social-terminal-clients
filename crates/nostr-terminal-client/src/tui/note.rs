//! Nostr-specific actions and attachment discovery.
use crate::api::event::{Event, Unsigned};

pub(super) fn draft(kind: u16, content: String, target: Option<&Event>) -> Unsigned {
    use crate::api::actions;
    if kind == 1 {
        return actions::post(content, target, None, None, "");
    }
    if kind == 7
        && let Some(e) = target
    {
        return actions::reaction(e, &content);
    }
    let tags = target
        .map(|e| {
            vec![
                vec!["e".into(), e.id.clone(), String::new()],
                vec!["p".into(), e.pubkey.clone()],
            ]
        })
        .unwrap_or_default();
    actions::draft(kind, tags, content)
}

pub(super) fn attachments(note: &Event) -> Vec<String> {
    crate::api::media::files(note)
        .iter()
        .filter_map(|f| f["url"].as_str().map(str::to_owned))
        .collect()
}
pub(super) fn pictures(note: &Event) -> Vec<String> {
    crate::api::media::files(note)
        .iter()
        .filter(|f| f["type"] != "video" && !f["url"].as_str().is_some_and(video))
        .filter_map(|f| f["url"].as_str().map(str::to_owned))
        .collect()
}
/// A video's advertised preview is an image; the video itself stays in the viewer.
pub(super) fn post_files(note: &Event) -> Vec<terminal_kit::post::File> {
    crate::api::media::files(note)
        .iter()
        .map(|f| {
            let url = if f["type"] == "video" || f["url"].as_str().is_some_and(video) {
                f["previewUrl"].as_str()
            } else {
                f["url"].as_str()
            };
            terminal_kit::post::File {
                preview: url
                    .filter(|u| crate::api::media::valid_url(u))
                    .map(str::to_owned),
                alt: f["description"].as_str().unwrap_or("").into(),
                kind: f["type"].as_str().unwrap_or("file").into(),
                aspect: None,
            }
        })
        .collect()
}

/// Only the explicit metadata URL: no avatar services, host rewrites or HTTP.
pub(super) fn avatar(metadata: &serde_json::Value) -> Option<&str> {
    metadata["picture"]
        .as_str()
        .filter(|url| url.starts_with("https://") && crate::api::media::valid_url(url))
}

pub(super) fn video(raw: &str) -> bool {
    crate::api::media::is_video(raw)
}
pub(super) fn has_video(note: &Event) -> bool {
    crate::api::media::files(note)
        .iter()
        .any(|f| f["type"] == "video" || f["url"].as_str().is_some_and(video))
}

#[cfg(test)]
mod tests {
    use super::*;
    use k256::{elliptic_curve::Generate, schnorr::SigningKey};

    #[test]
    fn video_imeta_is_not_sent_to_the_picture_decoder() {
        let event = Event::sign(
            &SigningKey::generate(),
            1,
            1,
            vec![
                vec![
                    "imeta".into(),
                    "url http://127.0.0.1/opaque".into(),
                    "m video/mp4".into(),
                    "image http://127.0.0.1/preview.png".into(),
                ],
                vec![
                    "imeta".into(),
                    "url http://127.0.0.1/picture.png".into(),
                    "m image/png".into(),
                ],
            ],
            "http://127.0.0.1/video.webm".into(),
        )
        .unwrap();
        let files = post_files(&event);
        assert_eq!(files.len(), 3);
        assert_eq!(files[0].kind, "video");
        assert!(files[0].preview.is_none());
        assert!(has_video(&event));
        assert_eq!(pictures(&event), ["http://127.0.0.1/picture.png"]);
        assert_eq!(
            post_files(&event)
                .into_iter()
                .filter_map(|f| f.preview)
                .collect::<Vec<_>>(),
            [
                "http://127.0.0.1/preview.png",
                "http://127.0.0.1/picture.png"
            ]
        );
    }
}

#[cfg(test)]
mod avatar_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn avatar_is_only_the_exact_https_metadata_url() {
        let url = "https://127.0.0.1:4443/avatar.png?size=small";
        let metadata = json!({"picture":url});
        assert_eq!(avatar(&metadata), Some(url));
        for value in [
            json!({}),
            json!({"picture":12}),
            json!({"picture":""}),
            json!({"picture":"http://127.0.0.1/avatar.png"}),
            json!({"picture":"file:///tmp/avatar.png"}),
            json!({"picture":"https://user:password@127.0.0.1/avatar.png"}),
        ] {
            assert_eq!(avatar(&value), None);
        }
    }
}

/// First playable video, including the original of a repost.
pub(super) fn video_url(note: &Event) -> Option<String> {
    let embedded = crate::api::actions::reposted(note);
    crate::api::media::files(embedded.as_ref().unwrap_or(note))
        .iter()
        .find(|f| f["type"] == "video" || f["url"].as_str().is_some_and(video))
        .and_then(|f| f["url"].as_str())
        .filter(|u| crate::api::media::valid_url(u))
        .map(str::to_string)
}
