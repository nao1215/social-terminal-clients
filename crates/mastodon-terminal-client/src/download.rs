//! Saving the files attached to statuses: where, under what name, and how
//! much. Identical files are reused; different bytes get numbered names.

use std::path::{Path, PathBuf};
use std::time::Duration;

use terminal_kit::download::{CopyError, FileError, SavedFile, copy_within, save_file};

use crate::api::types::Media;
use crate::error::{Error, Result};

/// Largest file a download saves, as bsky's and msky's.
pub(crate) const MAX_DOWNLOAD_BYTES: u64 = 200 * 1024 * 1024;

/// How long one download may take: a video of 200 MB on a slow link takes
/// minutes, where an API call gets 30 s.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// Environment variable naming the folder downloads are saved in.
pub(crate) const DOWNLOAD_DIR_ENV: &str = "MSTDN_DOWNLOAD_DIR";

/// Where files are saved: `-o`, else `MSTDN_DOWNLOAD_DIR`, else `mstdn` in
/// the platform download folder (`~/Downloads/mstdn`), as msky keeps its own.
pub(crate) fn download_dir(output: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(dir) = output.filter(|d| !d.as_os_str().is_empty()) {
        return Ok(dir);
    }
    if let Some(dir) = std::env::var_os(DOWNLOAD_DIR_ENV).filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join("Downloads")))
        .map(|d| d.join("mstdn"))
        .ok_or_else(|| {
            Error::io("there is no download folder")
                .with_hint(format!("pass -o DIR or set {DOWNLOAD_DIR_ENV}"))
        })
}

/// The extensions each MIME type is saved with, the usual one first.
/// Mastodon says only what kind a file is (`image`, `video`...), so the
/// type the file is served as decides, else the extension of its address
/// when it is one of its kind's; a file of a type not listed is saved as
/// `.bin`: a picture served as `cat.exe` must not be saved as a program.
const EXTENSIONS: &[(&str, &[&str])] = &[
    ("image/jpeg", &["jpg", "jpeg"]),
    ("image/png", &["png"]),
    ("image/apng", &["png", "apng"]),
    ("image/gif", &["gif"]),
    ("image/webp", &["webp"]),
    ("image/avif", &["avif"]),
    ("image/bmp", &["bmp"]),
    ("image/heic", &["heic"]),
    ("image/jxl", &["jxl"]),
    ("video/mp4", &["mp4", "m4v"]),
    ("video/webm", &["webm"]),
    ("video/quicktime", &["mov"]),
    ("audio/mpeg", &["mp3"]),
    ("audio/ogg", &["ogg", "oga", "opus"]),
    ("audio/opus", &["opus"]),
    ("audio/wav", &["wav"]),
    ("audio/x-wav", &["wav"]),
    ("audio/flac", &["flac"]),
    ("audio/mp4", &["m4a"]),
    ("audio/aac", &["aac"]),
];

/// The MIME types whose files are of Mastodon's `kind`.
fn of_kind(kind: &str, mime: &str) -> bool {
    match kind {
        "image" => mime.starts_with("image/"),
        "video" | "gifv" => mime.starts_with("video/"),
        "audio" => mime.starts_with("audio/"),
        _ => false,
    }
}

/// The extension a file of `kind` at `url`, served as `served`, is saved
/// with.
fn extension(kind: &str, url: &str, served: Option<&str>) -> &'static str {
    if let Some(mime) = served {
        let mime = mime
            .split(';')
            .next()
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        if let Some((_, exts)) = EXTENSIONS.iter().find(|(m, _)| *m == mime) {
            return exts.first().copied().unwrap_or("bin");
        }
    }
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let last = path.rsplit('/').next().unwrap_or("");
    let given = last
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    EXTENSIONS
        .iter()
        .filter(|(m, _)| of_kind(kind, m))
        .flat_map(|(_, exts)| exts.iter())
        .find(|e| **e == given)
        .copied()
        .unwrap_or("bin")
}

/// `<author>-<status id>-<n>`, using the shared portable naming rule.
pub(crate) fn file_stem(author: &str, status_id: &str, n: usize) -> String {
    format!(
        "{}-{n}",
        terminal_kit::download::post_stem(author, status_id)
    )
}

/// MIME derived from the API attachment kind and original URL extension.
pub(crate) fn mime(media: &Media) -> Option<&'static str> {
    let ext = extension(&media.kind, media.source()?, None);
    EXTENSIONS
        .iter()
        .find(|(m, exts)| of_kind(&media.kind, m) && exts.contains(&ext))
        .map(|(m, _)| *m)
}

/// Whether `url` is an http(s) address with something after the scheme.
fn is_web_address(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    ["https://", "http://"]
        .iter()
        .any(|p| lower.starts_with(p) && lower.len() > p.len())
}

/// `n` bytes in MB, rounded up, for messages.
fn megabytes(n: u64) -> u64 {
    n.div_ceil(1024 * 1024)
}

/// Save `media` in `dir` as `stem.<ext>` (or `stem-2.<ext>`...), and say
/// where.
pub(crate) fn save(
    agent: &ureq::Agent,
    media: &Media,
    dir: &Path,
    stem: &str,
) -> Result<SavedFile> {
    let url = media
        .source()
        .ok_or_else(|| Error::api(format!("{stem}: the server gave no address for the file")))?;
    if !is_web_address(url) {
        return Err(Error::api(format!(
            "{} is not an http(s) address; nothing was written",
            crate::text::one_line(url)
        )));
    }
    let too_big = || {
        Error::api(format!(
            "{url} is larger than {} MB, the most mstdn saves; nothing was written",
            megabytes(MAX_DOWNLOAD_BYTES)
        ))
    };
    let mut resp = agent
        .get(url)
        .config()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        // A file is often on a CDN the server's address sends to.
        .max_redirects(5)
        .build()
        .call()
        .map_err(|e| Error::api(format!("cannot download {url}: {e}")))?;
    if !resp.status().is_success() {
        return Err(Error::api(format!(
            "cannot download {url}: HTTP {}",
            resp.status().as_u16()
        )));
    }
    let header = |name: &str| {
        resp.headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
    };
    let declared = header("content-length").and_then(|v| v.trim().parse::<u64>().ok());
    if declared.is_some_and(|n| n > MAX_DOWNLOAD_BYTES) {
        return Err(too_big());
    }
    let name = format!(
        "{stem}.{}",
        extension(&media.kind, url, header("content-type").as_deref())
    );
    std::fs::create_dir_all(dir)
        .map_err(|e| Error::io(format!("cannot create {}: {e}", dir.display())))?;
    // One byte past the limit is read, so a body that goes over it is told
    // from one that ends on it.
    let mut body = resp
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD_BYTES + 1)
        .reader();
    save_file(dir, &name, |f| {
        copy_within(&mut body, f, MAX_DOWNLOAD_BYTES)
    })
    .map_err(|e| download_error(e, dir, &name, url))
}

/// Preserve this client's diagnostics and exit classes for shared file failures.
fn download_error(error: FileError, dir: &Path, name: &str, url: &str) -> Error {
    match error {
        FileError::NoAvailableName => Error::io(format!(
            "{} has too many files named like {name}",
            dir.display()
        )),
        FileError::Failed {
            path,
            cause,
            cleanup,
        } => {
            let error = match cause {
                CopyError::Read(e) => Error::api(format!("cannot download {url}: {e}")),
                CopyError::Write(e) => Error::io(format!("cannot write {}: {e}", path.display())),
                CopyError::Limit(limit) => Error::api(format!(
                    "{url} is larger than {} MB, the most mstdn saves; nothing was written",
                    megabytes(limit)
                )),
            };
            match cleanup {
                Some(left) => Error::new(
                    error.kind(),
                    format!(
                        "{}; cannot remove {}: {left}",
                        error.message(),
                        path.display()
                    ),
                ),
                None => error,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[test]
    fn names_include_the_remote_author_and_files_have_mime() {
        assert_eq!(
            file_stem("alice@remote.test", "42", 1),
            "alice_remote.test-42-1"
        );
        let media = Media {
            kind: "image".into(),
            url: Some("http://localhost/a.png".into()),
            ..Default::default()
        };
        assert_eq!(mime(&media), Some("image/png"));
    }

    #[rstest]
    #[case::served_type_wins("image", "https://c.test/a.exe", Some("image/png"), "png")]
    #[case::served_with_parameters(
        "video",
        "https://c.test/a",
        Some("video/webm; codecs=vp9"),
        "webm"
    )]
    #[case::address_of_its_kind("image", "https://c.test/original/a.JPEG?x=1", None, "jpeg")]
    #[case::gifv_is_a_video(
        "gifv",
        "https://c.test/a.mp4",
        Some("application/octet-stream"),
        "mp4"
    )]
    #[case::address_not_of_its_kind("image", "https://c.test/a.mp4", None, "bin")]
    #[case::program(
        "unknown",
        "https://c.test/tool.exe",
        Some("application/x-msdownload"),
        "bin"
    )]
    #[case::no_extension("audio", "https://c.test/sound", None, "bin")]
    fn a_file_is_named_after_its_type(
        #[case] kind: &str,
        #[case] url: &str,
        #[case] served: Option<&str>,
        #[case] want: &str,
    ) {
        assert_eq!(extension(kind, url, served), want);
    }

    #[rstest]
    #[case("109372", "109372-2")]
    #[case("../../etc/passwd", "etcpasswd-2")]
    #[case("a/b\\c:d", "abcd-2")]
    #[case("", "post-2")]
    #[case("投稿", "post-2")]
    fn a_name_never_leaves_the_folder(#[case] id: &str, #[case] want: &str) {
        assert_eq!(file_stem("alice", id, 2), format!("alice-{want}"));
    }

    #[rstest]
    #[case("https://cdn.test/a.png", true)]
    #[case("HTTP://cdn.test/a.png", true)]
    #[case("https://", false)]
    #[case("file:///etc/passwd", false)]
    #[case("ftp://cdn.test/a.png", false)]
    #[case("javascript:alert(1)", false)]
    #[case("/files/a.png", false)]
    fn only_web_addresses_are_fetched(#[case] url: &str, #[case] want: bool) {
        assert_eq!(is_web_address(url), want);
    }

    // A file that is not at a web address is refused before anything is
    // fetched or written.
    #[rstest]
    #[case(Some("file:///etc/passwd"))]
    #[case(None)]
    fn a_file_that_cannot_be_saved_writes_nothing(#[case] url: Option<&str>) {
        let dir = tempfile::tempdir().unwrap();
        let m = Media {
            url: url.map(str::to_string),
            kind: "image".into(),
            ..Default::default()
        };
        let e = save(&crate::api::agent(), &m, &dir.path().join("out"), "1-1").unwrap_err();
        assert_eq!(e.kind(), crate::error::Kind::Api, "{}", e.message());
        assert!(!dir.path().join("out").exists());
    }

    #[test]
    fn the_folder_given_wins() {
        assert_eq!(
            download_dir(Some(PathBuf::from("写真👨‍👩‍👧"))).unwrap(),
            PathBuf::from("写真👨‍👩‍👧")
        );
    }
    #[test]
    fn shared_failures_keep_mastodon_messages_and_exit_classes() {
        for (cause, kind, message) in [
            (
                CopyError::Limit(1024 * 1024 + 1),
                crate::error::Kind::Api,
                "u is larger than 2 MB, the most mstdn saves; nothing was written",
            ),
            (
                CopyError::Write(std::io::Error::other("full")),
                crate::error::Kind::Io,
                "cannot write partial.png: full",
            ),
        ] {
            let error = download_error(
                FileError::Failed {
                    path: PathBuf::from("partial.png"),
                    cause,
                    cleanup: None,
                },
                Path::new("downloads"),
                "1-1.png",
                "u",
            );
            assert_eq!(error.kind(), kind);
            assert_eq!(error.message(), message);
        }
    }
}
