//! Blossom BUD-01/02 authorization and NIP-92 attachment metadata.
use super::{
    Client,
    actions::{draft, now, tag},
    event::Event,
};
use crate::error::{Error, Result};
use base64::{Engine, engine::general_purpose::STANDARD};
use k256::sha2::{Digest, Sha256};
use serde_json::{Value, json};
use std::{io::Read, path::Path};

pub(crate) fn server_url(value: &str) -> Result<String> {
    let url =
        url::Url::parse(value).map_err(|_invalid| Error::file("invalid Blossom server URL"))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::file(
            "Blossom server requires http(s), host and no credentials/query/fragment",
        ));
    }
    Ok(url.to_string().trim_end_matches('/').into())
}
pub(crate) fn files(event: &Event) -> Vec<Value> {
    if let Some(inner) = super::actions::reposted(event) {
        return files(&inner);
    }
    let mut files = Vec::new();
    for tag in &event.tags {
        if tag.first().is_none_or(|s| s != "imeta") {
            continue;
        }
        let field = |key: &str| {
            tag.iter()
                .skip(1)
                .filter_map(|s| s.split_once(' '))
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v)
        };
        let Some(url) = field("url").filter(|u| valid_url(u)) else {
            continue;
        };
        let mime = field("m");
        let kind = if mime.is_some_and(|m| m.starts_with("video/")) {
            "video"
        } else if mime.is_some_and(|m| m.starts_with("image/")) {
            "image"
        } else {
            "file"
        };
        if !files.iter().any(|f: &Value| f["url"] == url) {
            files.push(json!({"id":field("x"),"url":url,"previewUrl":field("image"),"type":kind,"mime":mime,"description":field("alt"),"sha256":field("x"),"size":field("size").and_then(|s|s.parse::<u64>().ok()),"dimensions":field("dim")}));
        }
    }
    for raw in content_urls(event) {
        let Some((kind, mime)) = inferred_type(raw) else {
            continue;
        };
        if !files.iter().any(|f| f["url"] == raw) {
            files.push(json!({"id":null,"url":raw,"previewUrl":null,"type":kind,"mime":mime,"description":null}));
        }
    }
    files.sort_by_key(|f| {
        event
            .content
            .find(f["url"].as_str().unwrap_or(""))
            .unwrap_or(usize::MAX)
    });
    files
}
/// The web addresses written in the text of `event`, in order, with the
/// brackets and quotes around them taken off.
fn content_urls(event: &Event) -> impl Iterator<Item = &str> {
    event
        .content
        .split_whitespace()
        .map(|raw| raw.trim_matches(['(', ')', '[', ']', '<', '>', ',', '"']))
        .filter(|raw| valid_url(raw))
}

/// The web links of `event` that are not its files, in order and each
/// once: a page, or a file without a media extension.
pub(crate) fn links(event: &Event) -> Vec<String> {
    if let Some(inner) = super::actions::reposted(event) {
        return links(&inner);
    }
    let files = files(event);
    let mut out: Vec<String> = Vec::new();
    for url in content_urls(event) {
        if !files.iter().any(|f| f["url"] == url) && !out.iter().any(|u| u == url) {
            out.push(url.to_owned());
        }
    }
    out
}

pub(crate) fn valid_url(raw: &str) -> bool {
    url::Url::parse(raw).is_ok_and(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.host_str().is_some()
            && u.username().is_empty()
            && u.password().is_none()
    })
}
impl Client<'_> {
    pub(crate) fn upload(&self, path: &Path, alt: &str) -> Result<Vec<String>> {
        if self.config.blossom_servers.is_empty() {
            return Err(Error::unavailable(
                "upload requires blossomServers in config.json",
            ));
        }
        let file = std::fs::File::open(path).map_err(Error::file)?;
        let mut data = Vec::new();
        file.take(100 * 1024 * 1024 + 1)
            .read_to_end(&mut data)
            .map_err(Error::file)?;
        if data.len() > 100 * 1024 * 1024 {
            return Err(Error::usage("attachment exceeds 100 MiB"));
        }
        let data = terminal_kit::media::metadata::strip(&path.display().to_string(), &data)
            .map_err(Error::usage)?;
        use terminal_kit::media::metadata::{Format, format};
        let mime = match format(&data) {
            Some(Format::Jpeg) => "image/jpeg",
            Some(Format::Png) => "image/png",
            Some(Format::Gif) => "image/gif",
            Some(Format::WebP) => "image/webp",
            Some(Format::Mp4) => "video/mp4",
            Some(Format::WebM) => "video/webm",
            None => return Err(Error::usage("unsupported attachment format")),
        };
        let hash = hex::encode(Sha256::digest(&data));
        let auth = self.sign(draft(
            24242,
            vec![
                tag("t", "upload"),
                tag("x", &hash),
                tag("expiration", &(now()? + 300).to_string()),
            ],
            "Upload attachment".into(),
        ))?;
        let authorization = format!(
            "Nostr {}",
            STANDARD.encode(serde_json::to_vec(&auth).map_err(Error::usage)?)
        );
        let mut errors = Vec::new();
        // Servers are tried in configured order; a successful upload ends the attempt.
        for server in &self.config.blossom_servers {
            let result = (|| {
                let bytes = terminal_kit::media::transfer::put(
                    &format!("{server}/upload"),
                    mime,
                    &authorization,
                    &data,
                    self.config.timeout,
                )
                .map_err(Error::network)?;
                let response: Value = serde_json::from_slice(&bytes).map_err(Error::network)?;
                let url = response["url"]
                    .as_str()
                    .filter(|u| valid_url(u))
                    .ok_or_else(|| Error::network("Blossom response has no valid URL"))?;
                if response["sha256"] != hash
                    || response["size"].as_u64() != Some(data.len() as u64)
                {
                    return Err(Error::network(
                        "Blossom response hash/size does not match upload",
                    ));
                }
                Ok(vec![
                    "imeta".into(),
                    format!("url {url}"),
                    format!("m {mime}"),
                    format!("x {hash}"),
                    format!("size {}", data.len()),
                    format!("alt {alt}"),
                ])
            })();
            match result {
                Ok(tag) => return Ok(tag),
                Err(e) => errors.push(e.error),
            }
        }
        Err(Error::network(errors.join("; ")))
    }
}

pub(crate) fn is_video(raw: &str) -> bool {
    inferred_type(raw).is_some_and(|(kind, _)| kind == "video")
}

fn inferred_type(raw: &str) -> Option<(&'static str, &'static str)> {
    if !valid_url(raw) {
        return None;
    }
    let url = url::Url::parse(raw).ok()?;
    let path = url.path().to_ascii_lowercase();
    let (_, ext) = path.rsplit_once('.')?;
    Some(match ext {
        "jpg" | "jpeg" => ("image", "image/jpeg"),
        "png" => ("image", "image/png"),
        "gif" => ("image", "image/gif"),
        "webp" => ("image", "image/webp"),
        "avif" => ("image", "image/avif"),
        "bmp" => ("image", "image/bmp"),
        "mp4" | "mov" | "m4v" => ("video", "video/mp4"),
        "webm" => ("video", "video/webm"),
        "mkv" => ("video", "video/x-matroska"),
        "avi" => ("video", "video/x-msvideo"),
        _ => return None,
    })
}
/// Largest file a download saves.
const MAX_DOWNLOAD_BYTES: u64 = 100 * 1024 * 1024;

pub(crate) fn download(event: &Event, dir: &Path) -> Result<Vec<Value>> {
    use std::io::Write;
    if let Some(inner) = super::actions::reposted(event) {
        return download(&inner, dir);
    }
    let mut saved = Vec::new();
    for (i, file) in files(event).iter().enumerate() {
        let url = file["url"]
            .as_str()
            .ok_or_else(|| Error::network("attachment URL missing"))?;
        let (data, served) =
            terminal_kit::media::transfer::get(url, MAX_DOWNLOAD_BYTES).map_err(Error::network)?;
        if let Some(hash) = file["sha256"].as_str()
            && hex::encode(Sha256::digest(&data)) != hash
        {
            return Err(Error::network("attachment SHA-256 mismatch"));
        }
        std::fs::create_dir_all(dir).map_err(Error::file)?;
        let name = format!(
            "{}-{}.{}",
            download_stem(event)?,
            i + 1,
            terminal_kit::download::detect_download_format(
                &data,
                served.as_deref(),
                file["mime"].as_str()
            )
        );
        let result = terminal_kit::download::save_file(dir, &name, |f| {
            f.write_all(&data)
                .map_err(terminal_kit::download::CopyError::Write)
        })
        .map_err(|e| Error::file(format!("cannot save attachment: {e:?}")))?;
        saved.push(json!({"postId":event.id,"type":file["type"],"url":url,"path":result.path,"size":data.len(),"existing":result.existing}));
    }
    Ok(saved)
}

/// What `nstr download` saves of `event` in `dir`: its files, then what its
/// links point to, and with `info` its text and links beside them.
pub(crate) fn save_note(event: &Event, dir: &Path, info: bool) -> Result<Vec<Value>> {
    let mut saved = download(event, dir)?;
    saved.extend(download_links(event, dir)?);
    if info {
        download_info(event, dir)?;
    }
    Ok(saved)
}

/// Save the pictures and videos the links of `event` point to, and report
/// every link: saved, or kept with the reason.
pub(crate) fn download_links(event: &Event, dir: &Path) -> Result<Vec<Value>> {
    if let Some(inner) = super::actions::reposted(event) {
        return download_links(&inner, dir);
    }
    let outcomes = terminal_kit::media::linked::save_post_links(
        dir,
        &download_stem(event)?,
        None,
        &links(event),
        MAX_DOWNLOAD_BYTES,
    );
    Ok(outcomes.iter().map(|o| o.json(&event.id)).collect())
}
fn download_stem(event: &Event) -> Result<String> {
    let npub = super::nip19::Identifier::Public(super::event::bytes(&event.pubkey)?).encode()?;
    Ok(terminal_kit::download::post_stem(
        &npub.chars().take(12).collect::<String>(),
        &event.id.chars().take(12).collect::<String>(),
    ))
}

pub(crate) fn download_info(event: &Event, dir: &Path) -> Result<()> {
    use std::io::Write;
    if let Some(inner) = super::actions::reposted(event) {
        return download_info(&inner, dir);
    }
    let post = crate::output::post(event)?;
    let value = json!({"uri": post["uri"], "url": post["url"], "author": post["user"]["username"],
        "createdAt": post["createdAt"], "text": event.content, "links": links(event)});
    std::fs::create_dir_all(dir).map_err(Error::file)?;
    terminal_kit::download::save_file(dir, &format!("{}.json", download_stem(event)?), |f| {
        f.write_all(value.to_string().as_bytes())
            .map_err(terminal_kit::download::CopyError::Write)
    })
    .map_err(|e| Error::file(format!("cannot save post info: {e:?}")))?;
    Ok(())
}

/// Match the other clients' platform download folder in both interfaces.
pub(crate) fn download_dir(output: Option<std::path::PathBuf>) -> Result<std::path::PathBuf> {
    output
        .or_else(|| {
            dirs::download_dir()
                .or_else(|| dirs::home_dir().map(|home| home.join("Downloads")))
                .map(|folder| folder.join("nstr"))
        })
        .ok_or_else(|| Error::file("cannot locate the download folder; pass -o DIR"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn download_format_contract() {
        terminal_kit::test_support::download::format_contract(|url, dir| {
            let event = Event::sign(
                &SigningKey::generate(),
                1,
                1,
                vec![vec![
                    "imeta".into(),
                    format!("url {url}"),
                    "m image/jpeg".into(),
                ]],
                String::new(),
            )
            .unwrap();
            let saved = download(&event, dir).unwrap();
            std::path::PathBuf::from(saved[0]["path"].as_str().unwrap())
        })
        .unwrap();
    }

    use k256::{elliptic_curve::Generate, schnorr::SigningKey};

    // A link that is not a media file is kept, not fetched: the address
    // here is loopback, the user's own network, so it is never asked for.
    #[test]
    fn links_that_are_not_attachments_are_kept_and_listed_in_info() {
        let event = Event::sign(
            &SigningKey::generate(),
            1,
            1,
            vec![],
            "見て 👨‍👩‍👧 (http://127.0.0.1:9/page) http://127.0.0.1:9/page nostr:npub1x".into(),
        )
        .unwrap();
        assert_eq!(links(&event), ["http://127.0.0.1:9/page"]);
        let dir = tempfile::tempdir().unwrap();
        assert!(download(&event, dir.path()).unwrap().is_empty());
        let saved = download_links(&event, dir.path()).unwrap();
        assert_eq!(
            saved,
            [
                json!({"postId": event.id, "type": "link", "url": "http://127.0.0.1:9/page", "reason": "local"})
            ]
        );
        download_info(&event, dir.path()).unwrap();
        let info = std::fs::read_dir(dir.path())
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let info: Value = serde_json::from_slice(&std::fs::read(info).unwrap()).unwrap();
        assert_eq!(info["links"], json!(["http://127.0.0.1:9/page"]));
    }

    #[test]
    fn attachment_extensions_use_mime_or_bytes() {
        assert_eq!(
            terminal_kit::download::detect_download_format(b"", None, Some("video/mp4")),
            "mp4"
        );
        assert_eq!(
            terminal_kit::download::detect_download_format(b"\x89PNG\r\n\x1a\n", None, None),
            "png"
        );
    }

    #[test]
    fn media_contract_deduplicates_urls_and_rejects_local_schemes() {
        let event = Event::sign(
            &SigningKey::generate(),
            1,
            1,
            vec![
                vec![
                    "imeta".into(),
                    "url https://example.invalid/video".into(),
                    "m video/mp4".into(),
                    "alt a cat".into(),
                ],
                vec!["imeta".into(), "url file:///secret".into()],
            ],
            "https://example.invalid/cat.png https://example.invalid/cat.png".into(),
        )
        .unwrap();
        let files = files(&event);
        assert_eq!(files.len(), 2);
        assert_eq!(files[1]["type"], "video");
        assert_eq!(files[1]["description"], "a cat");
        for file in files {
            for key in ["id", "type", "mime", "url", "previewUrl", "description"] {
                assert!(file.get(key).is_some());
            }
        }
    }
}
