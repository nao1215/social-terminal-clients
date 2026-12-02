//! Saving the files attached to notes: where, under what name, and how
//! much. Identical bytes reuse the existing file; different bytes get
//! a numbered name, as the other clients do.

use std::path::{Path, PathBuf};

pub(crate) use terminal_kit::download::MAX_DOWNLOAD_BYTES;
use terminal_kit::download::{
    CopyError, DOWNLOAD_TIMEOUT, FileError, SavedFile, save_download, save_file,
};

use crate::api::types::DriveFile;
use crate::error::{Error, Result};

/// Environment variable naming the folder downloads are saved in.
pub(crate) const DOWNLOAD_DIR_ENV: &str = "MSKY_DOWNLOAD_DIR";

/// Where files are saved: `-o`, else `MSKY_DOWNLOAD_DIR`, else `msky` in the
/// platform download folder (`~/Downloads/msky`), as bsky keeps its own.
pub(crate) fn download_dir(output: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(dir) = output.filter(|d| !d.as_os_str().is_empty()) {
        return Ok(dir);
    }
    if let Some(dir) = std::env::var_os(DOWNLOAD_DIR_ENV).filter(|d| !d.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|h| h.join("Downloads")))
        .map(|d| d.join("msky"))
        .ok_or_else(|| {
            Error::io("there is no download folder")
                .with_hint(format!("pass -o DIR or set {DOWNLOAD_DIR_ENV}"))
        })
}

/// `<author>-<note id>-<n>.<ext>`, with portable shared component rules.
pub(crate) fn file_name(author: &str, note_id: &str, n: usize, file: &DriveFile) -> String {
    format!(
        "{}-{n}.{}",
        terminal_kit::download::post_stem(author, note_id),
        terminal_kit::download::detect_download_format(&[], None, Some(&file.mime))
    )
}

/// Keep a remote author's server in the name, as the account handle does.
pub(crate) fn author(note: &crate::api::types::Note) -> String {
    match note.user.host.as_deref().filter(|h| !h.is_empty()) {
        Some(host) => format!("{}@{host}", note.user.username),
        None => note.user.username.clone(),
    }
}

/// The web links of `note` that Misskey's web client previews, in order:
/// not a silent one, and not the address of the note it quotes.
pub(crate) fn links(note: &crate::api::types::Note) -> Vec<String> {
    let skip: Vec<&str> = note
        .renote
        .iter()
        .flat_map(|q| [q.url.as_deref(), q.uri.as_deref()])
        .flatten()
        .collect();
    crate::mfm::previewed(note.text.as_deref().unwrap_or(""), &skip)
        .into_iter()
        .filter(|u| is_web_address(u))
        .collect()
}

/// Every web address `text` links to, in order and each once, silent
/// links (`?[...]`) included: what `--json` prints as a note's `links`.
pub(crate) fn text_links(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in crate::mfm::links(text) {
        if is_web_address(&l.url) && !out.contains(&l.url) {
            out.push(l.url);
        }
    }
    out
}

/// Archive the attachment owner's metadata with the media collision policy.
pub(crate) fn save_info(note: &crate::api::types::Note, origin: &str, dir: &Path) -> Result<()> {
    use std::io::Write;
    let author = author(note);
    let value = serde_json::json!({
        "uri": note.uri,
        "url": crate::cli::format::note_url(origin, &note.id),
        "author": author,
        "createdAt": note.created_at,
        "text": note.text,
        "links": links(note),
    });
    let name = format!(
        "{}.json",
        terminal_kit::download::post_stem(&author, &note.id)
    );
    std::fs::create_dir_all(dir).map_err(|e| Error::io(e.to_string()))?;
    save_file(dir, &name, |file| {
        file.write_all(value.to_string().as_bytes())
            .map_err(CopyError::Write)
    })
    .map_err(|e| {
        Error::io(crate::i18n::tf(
            "cannot save post info: {}",
            &[&format!("{e:?}")],
        ))
    })?;
    Ok(())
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

/// Save `file`, reusing identical bytes and reporting the resulting path.
pub(crate) fn save(
    agent: &ureq::Agent,
    file: &DriveFile,
    dir: &Path,
    name: &str,
) -> Result<SavedFile> {
    let url = file
        .url
        .as_deref()
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| Error::api(format!("{name}: the server gave no address for the file")))?;
    if !is_web_address(url) {
        return Err(Error::api(format!(
            "{} is not an http(s) address; nothing was written",
            crate::text::one_line(url)
        )));
    }
    let too_big = || {
        Error::api(format!(
            "{url} is larger than {} MB, the most msky saves; nothing was written",
            megabytes(MAX_DOWNLOAD_BYTES)
        ))
    };
    if file.size > MAX_DOWNLOAD_BYTES {
        return Err(too_big());
    }
    let mut resp = agent
        .get(url)
        .config()
        .timeout_global(Some(DOWNLOAD_TIMEOUT))
        .build()
        .call()
        .map_err(|e| Error::api(format!("cannot download {url}: {e}")))?;
    if !resp.status().is_success() {
        return Err(Error::api(format!(
            "cannot download {url}: HTTP {}",
            resp.status().as_u16()
        )));
    }
    let declared = resp
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    if declared.is_some_and(|n| n > MAX_DOWNLOAD_BYTES) {
        return Err(too_big());
    }
    let served = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned);
    std::fs::create_dir_all(dir)
        .map_err(|e| Error::io(format!("cannot create {}: {e}", dir.display())))?;
    // One byte past the limit is read, so a body that goes over it is told
    // from one that ends on it.
    let mut body = resp
        .body_mut()
        .with_config()
        .limit(MAX_DOWNLOAD_BYTES + 1)
        .reader();
    let stem = name.rsplit_once('.').map_or(name, |(stem, _)| stem);
    save_download(
        dir,
        stem,
        &mut body,
        MAX_DOWNLOAD_BYTES,
        served.as_deref(),
        Some(&file.mime),
    )
    .map_err(|e| download_error(e, dir, name, url))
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
                    "{url} is larger than {} MB, the most msky saves; nothing was written",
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

    // A line break ends an address; a silent link and one in brackets
    // count, each address once.
    #[test]
    fn text_links_are_every_web_link_once() {
        assert_eq!(
            text_links(
                "記事 👨‍👩‍👧\nhttps://example.com/a\n?[静か](https://example.com/b) <https://example.com/a> ftp://x.test"
            ),
            ["https://example.com/a", "https://example.com/b"]
        );
        assert!(text_links("@alice #タグ ❤️").is_empty());
    }

    #[test]
    fn download_format_contract() {
        terminal_kit::test_support::download::format_contract(|url, dir| {
            let f = DriveFile {
                url: Some(url.into()),
                ..file("picture.jpg", "image/jpeg")
            };
            save(
                &crate::api::agent(),
                &f,
                dir,
                &file_name("alice", "post", 1, &f),
            )
            .unwrap()
            .path
        })
        .unwrap();
    }

    use rstest::rstest;

    fn file(name: &str, mime: &str) -> DriveFile {
        DriveFile {
            name: name.into(),
            mime: mime.into(),
            ..Default::default()
        }
    }

    #[rstest]
    #[case::kept("cat.PNG", "image/png", "alice-9abc-1.png")]
    #[case::jpeg_spelled_long("写真.jpeg", "image/jpeg", "alice-9abc-1.jpg")]
    #[case::no_extension("noname", "image/jpeg", "alice-9abc-1.jpg")]
    #[case::disagrees_with_the_type("cat.exe", "image/png", "alice-9abc-1.png")]
    #[case::type_with_parameters("clip.webm", "video/webm; codecs=vp9", "alice-9abc-1.webm")]
    #[case::unknown_type("tool.exe", "application/x-msdownload", "alice-9abc-1.bin")]
    #[case::empty_type("data.csv", "", "alice-9abc-1.bin")]
    #[case::emoji_name("👨‍👩‍👧.mp4", "video/mp4", "alice-9abc-1.mp4")]
    fn a_file_is_named_after_its_note_and_its_type(
        #[case] name: &str,
        #[case] mime: &str,
        #[case] want: &str,
    ) {
        assert_eq!(file_name("alice", "9abc", 1, &file(name, mime)), want);
    }

    #[test]
    fn author_and_note_components_are_portable() {
        let picture = file("x.png", "image/png");
        for (author, id, expected) in [
            ("alice", "../../etc/shadow", "alice-etcshadow-2.png"),
            ("alice", "a/b\\c:d", "alice-abcd-2.png"),
            ("bob@remote.example", "n1", "bob_remote.example-n1-2.png"),
            ("../bad/user", "../note", "baduser-note-2.png"),
            ("", "", "author-post-2.png"),
            ("著者", "ノート", "author-post-2.png"),
        ] {
            assert_eq!(file_name(author, id, 2, &picture), expected);
        }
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

    // A file that is not at a web address, or that the server says is over
    // the limit, is refused before anything is fetched or written.
    #[rstest]
    #[case(Some("file:///etc/passwd"), 1)]
    #[case(None, 1)]
    #[case(Some("http://127.0.0.1:9/big.mp4"), MAX_DOWNLOAD_BYTES + 1)]
    fn a_file_that_cannot_be_saved_writes_nothing(#[case] url: Option<&str>, #[case] size: u64) {
        let dir = tempfile::tempdir().unwrap();
        let f = DriveFile {
            url: url.map(str::to_string),
            size,
            mime: "image/png".into(),
            ..Default::default()
        };
        let e = save(&crate::api::agent(), &f, &dir.path().join("out"), "n-1.png").unwrap_err();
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
    fn cleanup_diagnostics_keep_the_source_error_class() {
        let error = download_error(
            FileError::Failed {
                path: PathBuf::from("partial.png"),
                cause: CopyError::Read(std::io::Error::other("cut")),
                cleanup: Some(std::io::Error::other("denied")),
            },
            Path::new("downloads"),
            "n-1.png",
            "https://cdn.test/a",
        );
        assert_eq!(error.kind(), crate::error::Kind::Api);
        assert_eq!(
            error.message(),
            "cannot download https://cdn.test/a: cut; cannot remove partial.png: denied"
        );
    }
}
