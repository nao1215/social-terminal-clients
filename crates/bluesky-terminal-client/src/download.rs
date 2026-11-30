//! Original media downloads shared by the CLI and full-screen client.
//! Identical bytes reuse the existing file; collisions receive numbered names.

use serde_json::Value;
use std::path::Path;
use std::time::Duration;

use terminal_kit::download::{CopyError, FileError, SavedFile, save_file};

use crate::api::{
    self,
    types::{Media, Post},
};
use crate::error::{Error, Result};

/// Default and maximum CLI download limits in binary megabytes.
pub(crate) const DEFAULT_MAX_SIZE_MB: u64 = 200;
pub(crate) const MAX_SIZE_MB: u64 = 4096;
pub(crate) const MB: u64 = 1024 * 1024;

/// How long the author's DID document may take.
const DID_WITHIN: Duration = Duration::from_secs(5);

/// A saved file and the HLS quality actually used, if any.
#[derive(Debug)]
pub(crate) struct SavedDownload {
    pub path: std::path::PathBuf,
    pub existing: bool,
    pub variant: Option<String>,
    pub source: DownloadSource,
    pub original_unavailable: Option<OriginalUnavailable>,
    pub hls_quality_changed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DownloadSource {
    Original,
    Cdn,
    Hls,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OriginalUnavailable {
    NoBlobRef,
    DidLookup,
    BlobRequest,
    TooLarge,
    CidMismatch,
    InvalidPicture,
}

impl OriginalUnavailable {
    fn message(self) -> &'static str {
        match self {
            Self::NoBlobRef => crate::i18n::t("no original blob reference"),
            Self::DidLookup => crate::i18n::t("original server lookup failed"),
            Self::BlobRequest => crate::i18n::t("original blob request failed"),
            Self::TooLarge => crate::i18n::t("original exceeds the size limit"),
            Self::InvalidPicture => crate::i18n::t("original is not a supported picture"),
            Self::CidMismatch => crate::i18n::t("original CID mismatch"),
        }
    }
}

#[derive(Debug)]
struct DownloadBytes {
    bytes: Vec<u8>,
    served_mime: Option<String>,
}

impl SavedDownload {
    pub(crate) fn append_notice(&self, previous: Option<String>) -> Option<String> {
        match (previous, self.fallback_notice()) {
            (Some(previous), Some(notice)) if previous != notice => {
                Some(format!("{previous}; {notice}"))
            }
            (Some(previous), _) => Some(previous),
            (None, notice) => notice,
        }
    }

    pub(crate) fn fallback_notice(&self) -> Option<String> {
        let reason = self.original_unavailable?.message();
        let notice = match self.source {
            DownloadSource::Original => return None,
            DownloadSource::Cdn => crate::i18n::tf("saved CDN copy: {}", &[reason]),
            DownloadSource::Hls => crate::i18n::tf("saved HLS copy: {}", &[reason]),
        };
        Some(
            match self.variant.as_deref().filter(|_| self.hls_quality_changed) {
                Some(v) => format!(
                    "{}; {notice}",
                    crate::i18n::tf("saved lower HLS variant {}", &[v])
                ),
                None => notice,
            },
        )
    }
}

fn retryable(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::StatusCode(status) => matches!(status, 429 | 500 | 502 | 503 | 504),
        ureq::Error::Timeout(_) => true,
        ureq::Error::Io(e) => matches!(
            e.kind(),
            std::io::ErrorKind::TimedOut | std::io::ErrorKind::ConnectionReset
        ),
        _ => false,
    }
}

fn size_error(limit: u64) -> Error {
    Error::api(crate::i18n::tf(
        "the download exceeds the {} MB limit; use bsky download --max-size MB to save a larger file",
        &[&(limit / MB).to_string()],
    ))
}

/// Keep transport diagnostics independent of signed URLs and response bodies.
fn fetch_error(error: &ureq::Error, limit: u64) -> Error {
    match error {
        ureq::Error::StatusCode(status) => Error::api(format!("HTTP {status}")),
        ureq::Error::BodyExceedsLimit(_) => size_error(limit),
        ureq::Error::Timeout(_) => Error::api(crate::i18n::t("download request timed out")),
        ureq::Error::Io(e) if e.kind() == std::io::ErrorKind::TimedOut => {
            Error::api(crate::i18n::t("download request timed out"))
        }
        ureq::Error::Io(e) if e.kind() == std::io::ErrorKind::ConnectionReset => {
            Error::api(crate::i18n::t("download connection was reset"))
        }
        _ => Error::api(crate::i18n::t("download request failed")),
    }
}

fn fetch_bytes(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Vec<u8>> {
    fetch_media(agent, url, limit).map(|download| download.bytes)
}

fn fetch_media(agent: &ureq::Agent, url: &str, limit: u64) -> Result<DownloadBytes> {
    // Only E2E fixtures need to shorten the production 500/1000 ms backoff.
    let delay = std::env::var("BSKY_E2E_DOWNLOAD_RETRY_MS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(500)
        .min(500);
    for attempt in 0..3 {
        let result = (|| {
            let mut resp = agent.get(url).call()?;
            if !resp.status().is_success() {
                return Err(ureq::Error::StatusCode(resp.status().as_u16()));
            }
            let served_mime = resp
                .headers()
                .get("content-type")
                .and_then(|v| v.to_str().ok())
                .map(str::to_owned);
            let bytes = resp.body_mut().with_config().limit(limit).read_to_vec()?;
            Ok(DownloadBytes { bytes, served_mime })
        })();
        match result {
            Ok(bytes) => return Ok(bytes),
            Err(error) if attempt < 2 && retryable(&error) => {
                std::thread::sleep(std::time::Duration::from_millis(delay * (attempt + 1)));
            }
            Err(error) => return Err(fetch_error(&error, limit)),
        }
    }
    unreachable!("the third attempt always returns")
}

/// The original blob metadata, in the same order as the post's own media.
pub(crate) fn blob(post: &Post, index: usize) -> Option<&Value> {
    let mut embed = post.raw_record.get("embed")?;
    if embed["$type"] == "app.bsky.embed.recordWithMedia" {
        embed = embed.get("media")?;
    }
    match embed["$type"].as_str()? {
        "app.bsky.embed.images" => embed.get("images")?.get(index)?.get("image"),
        "app.bsky.embed.video" if index == 0 => embed.get("video"),
        _ => None,
    }
}

pub(crate) fn stem(post: &Post) -> String {
    terminal_kit::download::post_stem(
        &post.author.handle,
        post.uri.rsplit('/').next().unwrap_or("post"),
    )
}

fn did_document_url(did: &str, plc: &str) -> Option<String> {
    if did.starts_with("did:plc:") {
        return Some(format!("{}/{did}", plc.trim_end_matches('/')));
    }
    let web = did.strip_prefix("did:web:")?;
    let (host, path) = web.split_once(':').unwrap_or((web, ""));
    let host = host.replace("%3A", ":").replace("%3a", ":");
    Some(if path.is_empty() {
        format!("https://{host}/.well-known/did.json")
    } else {
        format!("https://{host}/{}/did.json", path.replace(':', "/"))
    })
}

/// A DID document is small and only lets the download keep the original, so
/// one quick try is enough: a slow or failing directory falls back to the CDN
/// copy instead of holding the download up.
fn did_document(agent: &ureq::Agent, url: &str, within: Duration) -> Option<Value> {
    const DID_DOCUMENT_LIMIT: u64 = 64 * 1024;
    let mut response = agent
        .get(url)
        .config()
        .timeout_global(Some(within))
        .build()
        .call()
        .ok()?;
    if !response.status().is_success() {
        return None;
    }
    let bytes = response
        .body_mut()
        .with_config()
        .limit(DID_DOCUMENT_LIMIT)
        .read_to_vec()
        .ok()?;
    serde_json::from_slice(&bytes).ok()
}

/// The CID a blob of `bytes` has: CIDv1 of the raw bytes with sha-256,
/// written in lower-case base32 with the `b` prefix.
fn blob_cid(bytes: &[u8]) -> String {
    use sha2::Digest;
    let mut raw = vec![0x01, 0x55, 0x12, 0x20];
    raw.extend_from_slice(&sha2::Sha256::digest(bytes));
    const ALPHABET: &[u8; 32] = b"abcdefghijklmnopqrstuvwxyz234567";
    let mut out = String::from("b");
    let (mut buffer, mut bits) = (0u32, 0u32);
    for byte in raw {
        buffer = (buffer << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buffer >> bits) & 31) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buffer << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn original(
    agent: &ureq::Agent,
    post: &Post,
    index: usize,
    limit: u64,
    plc: &str,
) -> std::result::Result<DownloadBytes, OriginalUnavailable> {
    use OriginalUnavailable::{BlobRequest, CidMismatch, DidLookup, NoBlobRef, TooLarge};
    let cid = blob(post, index)
        .and_then(|b| b.pointer("/ref/$link"))
        .and_then(Value::as_str)
        .ok_or(NoBlobRef)?;
    let url = did_document_url(&post.author.did, plc).ok_or(DidLookup)?;
    let doc = did_document(agent, &url, DID_WITHIN).ok_or(DidLookup)?;
    if doc
        .get("id")
        .and_then(Value::as_str)
        .is_some_and(|id| id != post.author.did)
    {
        return Err(DidLookup);
    }
    let pds = doc
        .get("service")
        .and_then(Value::as_array)
        .and_then(|services| {
            services
                .iter()
                .find(|s| s["type"] == "AtprotoPersonalDataServer")
        })
        .and_then(|service| service.get("serviceEndpoint"))
        .and_then(Value::as_str)
        .ok_or(DidLookup)?;
    if !pds.starts_with("https://") && !pds.starts_with("http://") {
        return Err(DidLookup);
    }
    let mut response = agent
        .get(format!(
            "{}/xrpc/com.atproto.sync.getBlob",
            pds.trim_end_matches('/')
        ))
        .query("did", &post.author.did)
        .query("cid", cid)
        .call()
        .map_err(|error| {
            // Keep the failure category, without exposing a signed URL or response body.
            drop(error);
            BlobRequest
        })?;
    if !response.status().is_success() {
        return Err(BlobRequest);
    }
    let served_mime = response
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    let bytes = response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()
        .map_err(|error| {
            if matches!(error, ureq::Error::BodyExceedsLimit(_)) {
                TooLarge
            } else {
                BlobRequest
            }
        })?;
    // Only accept bytes whose CID is the one in the post, even on a successful response.
    if blob_cid(&bytes) != cid {
        return Err(CidMismatch);
    }
    Ok(DownloadBytes { bytes, served_mime })
}

/// Save optional metadata using the same basename and collision policy.
pub(crate) fn save_info(post: &Post, dir: &Path) -> Result<()> {
    let record = post.record();
    let value = serde_json::json!({"uri": post.uri, "url": format!("https://bsky.app/profile/{}/post/{}", post.author.did, post.uri.rsplit('/').next().unwrap_or("")),
        "author": post.author.handle, "createdAt": record.created_at, "text": record.text, "links": post.links()});
    std::fs::create_dir_all(dir).map_err(|e| Error::io(e.to_string()))?;
    save_new(
        dir,
        &format!("{}.json", stem(post)),
        value.to_string().as_bytes(),
    )?;
    Ok(())
}

/// Save an original blob when available, falling back to CDN pictures or HLS.
pub(crate) fn save(
    post: &Post,
    media: &Media,
    index: usize,
    dir: Option<&Path>,
    max_size_mb: u64,
) -> Result<SavedDownload> {
    let dir = dir.ok_or_else(|| {
        Error::io(crate::i18n::t("there is no download folder"))
            .with_hint(crate::i18n::t("choose one on the settings screen (s)"))
    })?;
    let agent = api::agent();
    let limit = max_size_mb * MB;
    let plc =
        std::env::var("BSKY_PLC_DIRECTORY").unwrap_or_else(|_| "https://plc.directory".into());
    let original = original(&agent, post, index, limit, &plc).and_then(|download| {
        if matches!(media, Media::Image { .. }) && picture_name("picture", &download.bytes).is_err()
        {
            Err(OriginalUnavailable::InvalidPicture)
        } else {
            Ok(download)
        }
    });
    let mut variant = None;
    let mut hls_quality_changed = false;
    let (download, source, original_unavailable) = match original {
        Ok(download) => (download, DownloadSource::Original, None),
        Err(reason) => match media {
            Media::Image { url, .. } => (
                fetch_media(&agent, url, limit)?,
                DownloadSource::Cdn,
                Some(reason),
            ),
            Media::Video { playlist, .. } => {
                let (bytes, chosen, lower) = hls_bytes(&agent, post, index, playlist, limit)?;
                variant = chosen;
                hls_quality_changed = lower;
                // The HLS adapter joins MPEG-TS segments, including direct playlists.
                (
                    DownloadBytes {
                        bytes,
                        served_mime: Some("video/mp2t".into()),
                    },
                    DownloadSource::Hls,
                    Some(reason),
                )
            }
        },
    };
    let declared = blob(post, index).and_then(|b| b["mimeType"].as_str());
    let extension = terminal_kit::download::detect_download_format(
        &download.bytes,
        download.served_mime.as_deref(),
        declared,
    );
    let name = format!("{}-{}.{}", stem(post), index + 1, extension);
    let name = if matches!(media, Media::Image { .. }) {
        picture_name(&name, &download.bytes)?
    } else {
        name
    };
    std::fs::create_dir_all(dir).map_err(|e| {
        Error::io(crate::i18n::tf(
            "cannot create {}: {}",
            &[&(dir.display()).to_string(), &e.to_string()],
        ))
    })?;
    let saved = save_new(dir, &name, &download.bytes)?;
    Ok(SavedDownload {
        path: saved.path,
        existing: saved.existing,
        variant,
        source,
        original_unavailable,
        hls_quality_changed,
    })
}

fn context(post: &Post, index: usize, variant: &str, error: Error) -> Error {
    Error::api(crate::i18n::tf(
        "post {}, file {}, variant {}: {}",
        &[
            &post.uri,
            &(index + 1).to_string(),
            variant,
            error.message(),
        ],
    ))
}

fn variant_label(variant: &crate::hls::Variant) -> String {
    variant.resolution.map_or_else(
        || crate::i18n::tf("{} bit/s", &[&variant.bandwidth.to_string()]),
        |(w, h)| format!("{w}x{h}"),
    )
}

fn hls_bytes(
    agent: &ureq::Agent,
    post: &Post,
    index: usize,
    playlist: &str,
    limit: u64,
) -> Result<(Vec<u8>, Option<String>, bool)> {
    let master_label = crate::i18n::t("master playlist");
    let master =
        fetch_bytes(agent, playlist, limit).map_err(|e| context(post, index, master_label, e))?;
    let master = String::from_utf8_lossy(&master);
    let variants = crate::hls::download_variants(&master, playlist);
    if variants.is_empty() {
        return download_segments(agent, &master, playlist, limit)
            .map(|bytes| (bytes, None, false))
            .map_err(|e| context(post, index, crate::i18n::t("media playlist"), e));
    }
    let mut failure = None;
    for (position, variant) in variants.iter().enumerate() {
        let result = fetch_bytes(agent, &variant.url, limit).and_then(|text| {
            download_segments(agent, &String::from_utf8_lossy(&text), &variant.url, limit)
        });
        let label = variant_label(variant);
        match result {
            Ok(bytes) => return Ok((bytes, Some(label), position > 0)),
            Err(error) => failure = Some(context(post, index, &label, error)),
        }
    }
    Err(failure.unwrap_or_else(|| {
        Error::api(crate::i18n::t(
            "the video's playlist lists nothing to download",
        ))
    }))
}

fn download_segments(agent: &ureq::Agent, text: &str, url: &str, limit: u64) -> Result<Vec<u8>> {
    let segments = crate::hls::segments(text, url);
    let count = segments.len();
    if count == 0 {
        return Err(Error::api(crate::i18n::t(
            "the video's playlist lists nothing to download",
        )));
    }
    let mut index = 0;
    join_segments(segments, limit, |seg| {
        index += 1;
        fetch_bytes(agent, seg, limit).map_err(|e| {
            Error::api(crate::i18n::tf(
                "segment {} of {}: {}",
                &[&index.to_string(), &count.to_string(), e.message()],
            ))
        })
    })
}

/// The segments of a video fetched with `fetch` and joined, refused once
/// they come to more than `limit` bytes: each is limited on its own, and a
/// playlist may list any number of them.
fn join_segments(
    segments: impl IntoIterator<Item = String>,
    limit: u64,
    mut fetch: impl FnMut(&str) -> Result<Vec<u8>>,
) -> Result<Vec<u8>> {
    let mut all = Vec::new();
    for seg in segments {
        let bytes = fetch(&seg)?;
        if bytes.len() as u64 > limit.saturating_sub(all.len() as u64) {
            return Err(size_error(limit));
        }
        all.extend(bytes);
    }
    Ok(all)
}

/// `name` with the extension of the picture `bytes` hold. The server's
/// address names the file, but only the bytes say what it is: a picture at
/// an address ending in `.exe` must not be saved as a program, and what is
/// not a picture at all is not saved.
// Bluesky's image adapter still refuses non-picture payloads.
fn picture_name(name: &str, bytes: &[u8]) -> Result<String> {
    let ext = terminal_kit::download::detect_download_format(bytes, None, None);
    if !matches!(ext, "jpg" | "png" | "gif" | "webp") {
        return Err(Error::api(crate::i18n::tf(
            "{} is not a picture bsky can save; nothing was written",
            &[name],
        )));
    }
    Ok(Path::new(name)
        .with_extension(ext)
        .to_string_lossy()
        .into_owned())
}

/// Write `bytes` to `name`, reusing identical content or numbering collisions. A
/// name is taken when anything is there, a link to nothing included: the
/// file is created only if it does not exist (`create_new`), so nothing is
/// overwritten or written through a link, even if it appears meanwhile.
fn save_new(dir: &std::path::Path, name: &str, bytes: &[u8]) -> Result<SavedFile> {
    use std::io::Write;
    save_file(dir, name, |f| f.write_all(bytes).map_err(CopyError::Write))
        .map_err(|e| download_error(e, dir, name))
}

/// Preserve translated filesystem diagnostics for already fetched media.
fn download_error(error: FileError, dir: &std::path::Path, name: &str) -> Error {
    match error {
        FileError::NoAvailableName => Error::io(crate::i18n::tf(
            "{} has too many files named like {}",
            &[&dir.display().to_string(), name],
        )),
        FileError::Failed {
            path,
            cause,
            cleanup,
        } => {
            // This client writes an already bounded byte slice, so it cannot
            // produce source-read or limit errors here.
            let detail = match cause {
                CopyError::Read(e) | CopyError::Write(e) => e.to_string(),
                CopyError::Limit(limit) => limit.to_string(),
            };
            let shown = path.display().to_string();
            let mut why = crate::i18n::tf("cannot write {}: {}", &[&shown, &detail]);
            if let Some(left) = cleanup {
                why.push_str("; ");
                why.push_str(&crate::i18n::tf(
                    "cannot remove {}: {}",
                    &[&shown, &left.to_string()],
                ));
            }
            Error::io(why)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn download_format_contract() {
        terminal_kit::test_support::download::format_contract(|url, dir| {
            let mut post = photo_post("unused");
            post.raw_record["embed"]["images"][0]["image"] =
                serde_json::json!({"mimeType":"image/jpeg"});
            let media = Media::Image {
                url: url.into(),
                thumb: url.into(),
                alt: String::new(),
                aspect: None,
            };
            save(&post, &media, 0, Some(dir), 1).unwrap().path
        })
        .unwrap();
    }

    #[test]
    fn original_failure_reasons_contract() {
        use terminal_kit::test_support::http::{reply, serve_http};
        let agent = api::agent();
        let mut cases = Vec::new();
        let mut missing = photo_post("cid");
        missing.raw_record = serde_json::json!({});
        cases.push((
            format!(
                "{:?}",
                original(&agent, &missing, 0, MB, "http://127.0.0.1:9")
            ),
            "Err(NoBlobRef)",
        ));
        let failed = serve_http(|_, _| Some(reply(503, "unavailable"))).unwrap();
        let post = photo_post(&blob_cid(b"picture"));
        cases.push((
            format!("{:?}", original(&agent, &post, 0, MB, failed.url())),
            "Err(DidLookup)",
        ));
        let endpoint = failed.url().to_string();
        let plc = serve_http(move |_, _| Some(reply(200, &serde_json::json!({
            "id":"did:plc:alice", "service":[{"type":"AtprotoPersonalDataServer", "serviceEndpoint":endpoint}]
        }).to_string()))).unwrap();
        cases.push((
            format!("{:?}", original(&agent, &post, 0, MB, plc.url())),
            "Err(BlobRequest)",
        ));
        let (plc, _pds) = author_servers(b"picture");
        cases.push((
            format!("{:?}", original(&agent, &post, 0, 2, plc.url())),
            "Err(TooLarge)",
        ));
        cases.push((
            format!(
                "{:?}",
                original(&agent, &photo_post(&blob_cid(b"other")), 0, MB, plc.url())
            ),
            "Err(CidMismatch)",
        ));
        assert!(cases.iter().all(|(got, want)| got == want), "{cases:?}");
    }

    #[test]
    fn an_original_saved_last_does_not_hide_an_earlier_copy_notice() {
        let saved = SavedDownload {
            path: "picture.png".into(),
            existing: false,
            variant: None,
            source: DownloadSource::Original,
            original_unavailable: None,
            hls_quality_changed: false,
        };
        assert_eq!(
            saved
                .append_notice(Some("saved CDN copy".into()))
                .as_deref(),
            Some("saved CDN copy")
        );
    }

    #[test]
    fn notices_keep_source_and_quality_change_separate() {
        let mut saved = SavedDownload {
            path: "video.ts".into(),
            existing: false,
            variant: None,
            source: DownloadSource::Original,
            original_unavailable: None,
            hls_quality_changed: false,
        };
        assert_eq!(saved.fallback_notice(), None);
        for reason in [
            OriginalUnavailable::NoBlobRef,
            OriginalUnavailable::DidLookup,
            OriginalUnavailable::BlobRequest,
            OriginalUnavailable::TooLarge,
            OriginalUnavailable::CidMismatch,
            OriginalUnavailable::InvalidPicture,
        ] {
            saved.original_unavailable = Some(reason);
            for source in [DownloadSource::Cdn, DownloadSource::Hls] {
                saved.source = source;
                let notice = saved.fallback_notice().unwrap();
                assert!(notice.contains(reason.message()));
                assert!(!notice.contains("lower"));
            }
        }
        saved.variant = Some("640x360".into());
        saved.hls_quality_changed = true;
        let notice = saved.fallback_notice().unwrap();
        assert!(notice.contains("saved lower HLS variant 640x360"));
        assert!(notice.contains("saved HLS copy"));
    }

    #[test]
    fn original_to_top_hls_notice_contract() {
        let saved = SavedDownload {
            path: "video.ts".into(),
            existing: false,
            variant: Some("1920x1080".into()),
            source: DownloadSource::Hls,
            original_unavailable: Some(OriginalUnavailable::NoBlobRef),
            hls_quality_changed: false,
        };
        assert!(saved.fallback_notice().is_some());
    }

    #[test]
    fn retry_classification_excludes_permanent_transport_failures() {
        use std::io::{Error as IoError, ErrorKind};
        assert!(retryable(&ureq::Error::Timeout(ureq::Timeout::Global)));
        for (kind, expected) in [
            (ErrorKind::ConnectionReset, true),
            (ErrorKind::TimedOut, true),
            (ErrorKind::PermissionDenied, false),
            (ErrorKind::InvalidData, false),
            (ErrorKind::ConnectionRefused, false),
        ] {
            assert_eq!(retryable(&ureq::Error::Io(IoError::from(kind))), expected);
        }
        assert!(!retryable(&ureq::Error::BodyExceedsLimit(1)));
        assert!(!retryable(&ureq::Error::BadUri("signed URL".into())));
    }

    #[test]
    fn retry_exhaustion_stops_at_three_attempts() {
        use terminal_kit::test_support::http::{reply, serve_http};
        let server = serve_http(|_, _| Some(reply(502, "bad gateway"))).unwrap();
        let error = fetch_bytes(&api::agent(), server.url(), MB).unwrap_err();
        assert_eq!(error.message(), "HTTP 502");
        assert_eq!(server.calls().len(), 3);
    }

    #[test]
    fn each_body_obeys_the_limit_including_the_exact_boundary() {
        use terminal_kit::test_support::http::{reply, serve_http};
        let server = serve_http(|_, _| Some(reply(200, "123456789"))).unwrap();
        assert_eq!(
            fetch_bytes(&api::agent(), server.url(), 9).unwrap(),
            b"123456789"
        );
        let error = fetch_bytes(&api::agent(), server.url(), 8).unwrap_err();
        assert!(error.message().contains("--max-size"), "{error}");
        assert_eq!(server.calls().len(), 2, "size errors must not retry");
    }

    #[rstest::rstest]
    #[case(500, 3)]
    #[case(502, 3)]
    #[case(503, 3)]
    #[case(504, 3)]
    #[case(429, 3)]
    #[case(404, 1)]
    #[case(403, 1)]
    #[case(501, 1)]
    fn transient_download_statuses_are_retried(#[case] status: u16, #[case] attempts: usize) {
        use terminal_kit::test_support::http::{reply, serve_http};
        let server =
            serve_http(move |_, n| Some(reply(if n < 2 { status } else { 200 }, "whole segment")))
                .unwrap();
        let result = fetch_bytes(&api::agent(), server.url(), DEFAULT_MAX_SIZE_MB * MB);
        assert_eq!(server.calls().len(), attempts);
        if attempts == 3 {
            assert_eq!(result.unwrap(), b"whole segment");
        } else {
            assert!(result.is_err());
        }
    }

    #[test]
    fn exhausted_segment_error_names_position_without_the_signed_url() {
        let post: Post = serde_json::from_value(serde_json::json!({
            "uri": "at://did:plc:alice/app.bsky.feed.post/p1",
            "author": {"did": "did:plc:alice", "handle": "alice.test"}
        }))
        .unwrap();
        use terminal_kit::test_support::http::{reply, serve_http};
        let server = serve_http(|request, _| {
            Some(match request.target.as_str() {
                "/master" => reply(
                    200,
                    "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=10,RESOLUTION=640x360\nv.m3u8\n",
                ),
                "/v.m3u8" => reply(
                    200,
                    "#EXTM3U\n#EXTINF:1,\na.ts\n#EXTINF:1,\nb.ts?secret=SIGNED\n#EXTINF:1,\nc.ts\n",
                ),
                "/a.ts" => reply(200, "first"),
                _ => reply(502, "bad gateway"),
            })
        })
        .unwrap();
        let media = Media::Video {
            playlist: format!("{}/master", server.url()),
            thumbnail: None,
            alt: String::new(),
            aspect: None,
        };
        let dir = tempfile::tempdir().unwrap();
        let error = save(&post, &media, 1, Some(dir.path()), DEFAULT_MAX_SIZE_MB).unwrap_err();
        for part in [&post.uri, "file 2", "640x360", "segment 2 of 3", "HTTP 502"] {
            assert!(error.message().contains(part), "{error}");
        }
        assert!(!error.message().contains("SIGNED"));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn exceeded_limit_explains_the_cli_workaround() {
        let error = join_segments(["one".into()], 1024 * 1024, |_| {
            Ok(vec![0; 1024 * 1024 + 1])
        })
        .unwrap_err();
        assert!(error.message().contains("1 MB"));
        assert!(error.message().contains("--max-size"), "{error}");
    }

    #[test]
    fn original_blob_and_did_document_follow_the_author() {
        assert_eq!(
            did_document_url("did:plc:alice", "http://localhost:1234").as_deref(),
            Some("http://localhost:1234/did:plc:alice")
        );
        assert_eq!(
            did_document_url("did:web:example.test", "unused").as_deref(),
            Some("https://example.test/.well-known/did.json")
        );
        assert_eq!(
            did_document_url("did:web:example.test:users:alice", "unused").as_deref(),
            Some("https://example.test/users/alice/did.json")
        );
        let p: crate::api::types::Post = serde_json::from_value(serde_json::json!({"record":{"embed":{"$type":"app.bsky.embed.recordWithMedia","media":{"$type":"app.bsky.embed.video","video":{"ref":{"$link":"cid"},"mimeType":"video/mp4"}}}}})).unwrap();
        assert_eq!(blob(&p, 0).unwrap()["mimeType"], "video/mp4");
    }

    #[test]
    fn a_blob_cid_is_the_raw_sha256_cidv1_in_base32() {
        assert_eq!(
            blob_cid(b""),
            "bafkreihdwdcefgh4dqkjv67uzcmw7ojee6xedzdetojuzjevtenxquvyku"
        );
    }

    fn photo_post(cid: &str) -> Post {
        serde_json::from_value(serde_json::json!({
            "uri": "at://did:plc:alice/app.bsky.feed.post/p1",
            "author": {"did": "did:plc:alice", "handle": "alice.test"},
            "record": {"embed": {"$type": "app.bsky.embed.images",
                "images": [{"image": {"ref": {"$link": cid}, "mimeType": "image/png"}}]}}
        }))
        .unwrap()
    }

    /// A PLC directory and a PDS that hands out `blob` for every getBlob.
    fn author_servers(
        blob: &'static [u8],
    ) -> (
        terminal_kit::test_support::http::MockServer,
        terminal_kit::test_support::http::MockServer,
    ) {
        use terminal_kit::test_support::http::{Response, serve_http};
        let pds = serve_http(move |_, _| {
            Some(Response {
                status: 200,
                headers: Vec::new(),
                body: blob.to_vec(),
            })
        })
        .unwrap();
        let endpoint = pds.url().to_string();
        let plc = serve_http(move |_, _| {
            Some(terminal_kit::test_support::http::reply(
                200,
                &serde_json::json!({"id": "did:plc:alice", "service": [
                    {"type": "AtprotoPersonalDataServer", "serviceEndpoint": endpoint}]})
                .to_string(),
            ))
        })
        .unwrap();
        (plc, pds)
    }

    // The PDS's bytes were saved as the original whatever they were: a PDS
    // that sent something other than the blob the post names had it saved
    // in place of the picture.
    #[test]
    fn an_original_is_kept_only_when_its_bytes_match_the_posts_cid() {
        let (plc, _pds) = author_servers(b"the real picture");
        let agent = api::agent();
        let good = photo_post(&blob_cid(b"the real picture"));
        assert_eq!(
            original(&agent, &good, 0, MB, plc.url())
                .map(|d| d.bytes)
                .as_deref(),
            Ok(b"the real picture".as_slice())
        );
        let other = photo_post(&blob_cid(b"another picture"));
        assert_eq!(
            original(&agent, &other, 0, MB, plc.url()).unwrap_err(),
            OriginalUnavailable::CidMismatch
        );
        let not_a_cid = photo_post("original-cid");
        assert_eq!(
            original(&agent, &not_a_cid, 0, MB, plc.url()).unwrap_err(),
            OriginalUnavailable::CidMismatch
        );
    }

    // A PLC directory that did not answer held the download for three
    // attempts of 30 s each before the copy on the CDN was tried.
    #[test]
    fn a_did_document_that_does_not_come_is_given_up_quickly_and_once() {
        use terminal_kit::test_support::http::serve_http;
        let silent = serve_http(|_, _| None).unwrap();
        let started = std::time::Instant::now();
        let url = format!("{}/did:plc:alice", silent.url());
        assert_eq!(
            did_document(&api::agent(), &url, Duration::from_millis(300)),
            None
        );
        assert!(
            started.elapsed() < Duration::from_secs(3),
            "{:?}",
            started.elapsed()
        );
        assert_eq!(silent.calls().len(), 1);
    }

    #[test]
    fn a_did_document_is_not_retried_and_stays_small() {
        use terminal_kit::test_support::http::{reply, serve_http};
        let busy = serve_http(|_, _| Some(reply(503, "busy"))).unwrap();
        assert_eq!(did_document(&api::agent(), busy.url(), DID_WITHIN), None);
        assert_eq!(busy.calls().len(), 1);
        let huge = format!("{{\"id\":\"{}\"}}", "x".repeat(2 * MB as usize));
        let big = serve_http(move |_, _| Some(reply(200, &huge))).unwrap();
        assert_eq!(did_document(&api::agent(), big.url(), DID_WITHIN), None);
    }

    fn encoded(format: image::ImageFormat) -> Vec<u8> {
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(2, 2)
            .write_to(&mut out, format)
            .unwrap();
        out.into_inner()
    }

    // A picture is saved with the extension of what it is, not of what its
    // address says: a post's picture at an address ending in .exe was
    // saved as an .exe, with whatever bytes the server sent.
    #[rstest::rstest]
    #[case::exe_that_is_a_png("setup.exe", image::ImageFormat::Png, "setup.png")]
    #[case::jpeg_named_png("photo.png", image::ImageFormat::Jpeg, "photo.jpg")]
    #[case::gif("anim.jpg", image::ImageFormat::Gif, "anim.gif")]
    #[case::webp("bafkreiabc.jpg", image::ImageFormat::WebP, "bafkreiabc.webp")]
    #[case::no_dot("picture", image::ImageFormat::Png, "picture.png")]
    fn a_picture_is_saved_as_what_it_is(
        #[case] name: &str,
        #[case] format: image::ImageFormat,
        #[case] want: &str,
    ) {
        assert_eq!(picture_name(name, &encoded(format)).unwrap(), want);
    }

    #[rstest::rstest]
    #[case::program(b"MZ\x90\x00 a program".as_slice())]
    #[case::script(b"#!/bin/sh\nrm -rf ~\n".as_slice())]
    #[case::html(b"<html>not found</html>".as_slice())]
    #[case::empty(b"".as_slice())]
    fn what_is_not_a_picture_is_not_saved(#[case] bytes: &[u8]) {
        let err = picture_name("setup.exe", bytes).unwrap_err();
        assert!(err.message().contains("is not a picture"), "{err}");
    }

    // The size limit held for each segment but not for the video: a playlist
    // of many segments was kept in memory whole, however large.
    #[test]
    fn a_video_download_stops_once_its_segments_pass_the_limit() {
        let segments = ["a", "b", "c", "d"].map(String::from);
        let mut fetched = Vec::new();
        let got = join_segments(segments.clone(), 15, |url| {
            fetched.push(url.to_string());
            Ok(vec![0; 10])
        });
        let e = got.unwrap_err();
        assert!(e.message().contains("MB"), "{}", e.message());
        assert_eq!(fetched, ["a", "b"], "fetched after the limit was passed");

        let all = join_segments(segments.clone(), 40, |_| Ok(vec![1; 10])).unwrap();
        assert_eq!(all.len(), 40);

        let e = join_segments(segments, 40, |url| {
            if url == "c" {
                Err(Error::api("gone"))
            } else {
                Ok(vec![1; 10])
            }
        })
        .unwrap_err();
        assert_eq!(e.message(), "gone");
    }
    #[test]
    fn shared_failures_keep_translated_write_and_cleanup_diagnostics() {
        let error = download_error(
            FileError::Failed {
                path: std::path::PathBuf::from("partial.jpg"),
                cause: CopyError::Write(std::io::Error::other("full")),
                cleanup: Some(std::io::Error::other("denied")),
            },
            std::path::Path::new("downloads"),
            "a.jpg",
        );
        assert_eq!(error.kind(), crate::error::Kind::Io);
        assert_eq!(
            error.message(),
            crate::i18n::tf("cannot write {}: {}", &["partial.jpg", "full"])
                + "; "
                + &crate::i18n::tf("cannot remove {}: {}", &["partial.jpg", "denied"])
        );
    }
}
