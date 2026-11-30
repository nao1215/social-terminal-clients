//! Collision-safe file creation and bounded streaming, without protocol policy.

use std::fs::File;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Largest file a download saves unless the client lets the user choose.
pub const MAX_DOWNLOAD_BYTES: u64 = 200 * 1024 * 1024;

/// How long one download may take: a video of 200 MB on a slow link takes
/// minutes, where an API call gets 30 s.
pub const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(600);

/// The operation that prevented a transfer from finishing.
#[derive(Debug)]
pub enum CopyError {
    /// Reading the source failed.
    Read(io::Error),
    /// Writing or syncing the destination failed.
    Write(io::Error),
    /// The source exceeded this byte limit.
    Limit(u64),
}

/// Failure to create or fill a uniquely named file.
#[derive(Debug)]
pub enum FileError {
    /// All 10,000 candidate names were already taken.
    NoAvailableName,
    /// Creation, transfer or syncing failed.
    Failed {
        /// The attempted destination; also the path left behind if cleanup failed.
        path: PathBuf,
        /// The original failure, preserved even when cleanup also fails.
        cause: CopyError,
        /// Failure to remove the partial file, if any; a missing file is harmless.
        cleanup: Option<io::Error>,
    },
}

/// Copy at most `limit` bytes, retrying interrupted reads and writes.
///
/// A source ending exactly at the limit succeeds. A chunk exceeding the
/// remaining allowance is not written. The caller owns any cleanup and syncing.
pub(crate) fn copy_within(
    from: &mut dyn Read,
    to: &mut dyn Write,
    limit: u64,
) -> Result<(), CopyError> {
    let mut buf = vec![0u8; 64 * 1024];
    let mut remaining = limit;
    loop {
        let n = match from.read(&mut buf) {
            Ok(0) => return Ok(()),
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(CopyError::Read(e)),
        };
        if n as u64 > remaining {
            return Err(CopyError::Limit(limit));
        }
        remaining -= n as u64;
        to.write_all(&buf[..n]).map_err(CopyError::Write)?;
    }
}

/// A completed download, including whether an identical file was reused.
#[derive(Debug)]
pub struct SavedFile {
    /// The existing or newly created file.
    pub path: PathBuf,
    /// True when no new file was needed.
    pub existing: bool,
}

/// Save once, reusing identical regular files and numbering different content
/// as `stem-2.ext`, `stem-3.ext`, through `stem-10000.ext`.
///
/// The caller provides an existing directory and a safe single-component name.
/// The writer runs once on a temporary file in that directory. Only a complete,
/// synced file is published, without replacing anything, including symlinks.
pub fn save_file(
    dir: &Path,
    name: &str,
    write: impl FnOnce(&mut File) -> Result<(), CopyError>,
) -> Result<SavedFile, FileError> {
    save_file_with_sync(dir, name, write, |temp| temp.as_file().sync_all())
}

/// Name a streamed download from at most 512 prefix bytes and save it atomically.
/// `stem` is a safe filename without its extension. MIME fallback and collision
/// handling follow [`detect_download_format`] and [`save_file`]. The byte limit
/// includes the prefix, which is written once along with the remaining stream.
pub fn save_download(
    dir: &Path,
    stem: &str,
    source: &mut dyn Read,
    limit: u64,
    served_mime: Option<&str>,
    declared_mime: Option<&str>,
) -> Result<SavedFile, FileError> {
    let mut prefix = Vec::new();
    source
        .take(512)
        .read_to_end(&mut prefix)
        .map_err(|error| FileError::Failed {
            path: dir.join(stem),
            cause: CopyError::Read(error),
            cleanup: None,
        })?;
    let ext = detect_download_format(&prefix, served_mime, declared_mime);
    let mut body = prefix.as_slice().chain(source);
    save_file(dir, &format!("{stem}.{ext}"), |file| {
        copy_within(&mut body, file, limit)
    })
}

// Sync is injectable so failure handling needs neither a full disk nor OS mocks.
fn save_file_with_sync(
    dir: &Path,
    name: &str,
    write: impl FnOnce(&mut File) -> Result<(), CopyError>,
    sync: impl FnOnce(&tempfile::NamedTempFile) -> io::Result<()>,
) -> Result<SavedFile, FileError> {
    let failed = |cause| FileError::Failed {
        path: dir.join(name),
        cause,
        cleanup: None,
    };
    let mut temp = tempfile::NamedTempFile::new_in(dir).map_err(|e| failed(CopyError::Write(e)))?;
    if let Err(cause) =
        write(temp.as_file_mut()).and_then(|()| sync(&temp).map_err(CopyError::Write))
    {
        let temporary_path = temp.path().to_owned();
        let cleanup = temp
            .close()
            .err()
            .filter(|e| e.kind() != io::ErrorKind::NotFound);
        return Err(FileError::Failed {
            path: if cleanup.is_some() {
                temporary_path
            } else {
                dir.join(name)
            },
            cause,
            cleanup,
        });
    }
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    for i in 1..=10_000 {
        let path = if i == 1 {
            dir.join(name)
        } else if ext.is_empty() {
            dir.join(format!("{stem}-{i}"))
        } else {
            dir.join(format!("{stem}-{i}.{ext}"))
        };
        if let Ok(meta) = std::fs::symlink_metadata(&path) {
            if meta.is_file() && same_bytes(temp.as_file_mut(), &path).unwrap_or(false) {
                temp.close().map_err(|e| failed(CopyError::Write(e)))?;
                return Ok(SavedFile {
                    path,
                    existing: true,
                });
            }
            continue;
        }
        match temp.persist_noclobber(&path) {
            Ok(_) => {
                return Ok(SavedFile {
                    path,
                    existing: false,
                });
            }
            Err(e) => {
                temp = e.file;
                if e.error.kind() == io::ErrorKind::AlreadyExists {
                    if std::fs::symlink_metadata(&path).is_ok_and(|m| m.is_file())
                        && same_bytes(temp.as_file_mut(), &path).unwrap_or(false)
                    {
                        temp.close().map_err(|e| failed(CopyError::Write(e)))?;
                        return Ok(SavedFile {
                            path,
                            existing: true,
                        });
                    }
                    continue;
                }
                let cleanup = temp
                    .close()
                    .err()
                    .filter(|e| e.kind() != io::ErrorKind::NotFound);
                return Err(FileError::Failed {
                    path,
                    cause: CopyError::Write(e.error),
                    cleanup,
                });
            }
        }
    }
    Err(FileError::NoAvailableName)
}

fn same_bytes(source: &mut File, path: &Path) -> io::Result<bool> {
    use std::io::Seek;
    let mut other = File::open(path)?;
    if source.metadata()?.len() != other.metadata()?.len() {
        return Ok(false);
    }
    source.rewind()?;
    let mut a = [0; 64 * 1024];
    let mut b = [0; 64 * 1024];
    loop {
        let n = source.read(&mut a)?;
        if n == 0 {
            return Ok(true);
        }
        other.read_exact(&mut b[..n])?;
        if a[..n] != b[..n] {
            return Ok(false);
        }
    }
}

/// A portable ASCII `<author>-<post id>` stem shared by media and info files.
/// Each component is capped at 100 bytes; `@` becomes `_`, and unsafe
/// characters and edge dots are removed. Empty components have stable fallbacks.
pub fn post_stem(author: &str, id: &str) -> String {
    fn component(value: &str, fallback: &str) -> String {
        let kept: String = value
            .chars()
            .map(|c| if c == '@' { '_' } else { c })
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
            .take(100)
            .collect();
        let kept = kept.trim_matches('.');
        if kept.is_empty() {
            fallback.into()
        } else {
            kept.into()
        }
    }
    let stem = format!("{}-{}", component(author, "author"), component(id, "post"));
    let base = stem.split('.').next().unwrap_or("").to_ascii_uppercase();
    if matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || ((base.starts_with("COM") || base.starts_with("LPT"))
            && base.len() == 4
            && base.as_bytes()[3].is_ascii_digit())
    {
        format!("_{stem}")
    } else {
        stem
    }
}

const DOWNLOAD_MIMES: &[(&str, &[&str])] = &[
    ("image/jpeg", &["jpg", "jpeg"]),
    ("image/png", &["png"]),
    ("image/apng", &["png", "apng"]),
    ("image/gif", &["gif"]),
    ("image/webp", &["webp"]),
    ("image/avif", &["avif"]),
    ("image/bmp", &["bmp"]),
    ("image/heic", &["heic"]),
    ("image/jxl", &["jxl"]),
    ("image/svg+xml", &["svg"]),
    ("video/mp2t", &["ts"]),
    ("video/x-msvideo", &["avi"]),
    ("video/mp4", &["mp4", "m4v"]),
    ("video/webm", &["webm"]),
    ("video/quicktime", &["mov"]),
    ("video/x-matroska", &["mkv"]),
    ("audio/mpeg", &["mp3"]),
    ("audio/ogg", &["ogg", "oga", "opus"]),
    ("audio/opus", &["opus"]),
    ("audio/wav", &["wav"]),
    ("audio/x-wav", &["wav"]),
    ("audio/flac", &["flac"]),
    ("audio/x-flac", &["flac"]),
    ("audio/mp4", &["m4a"]),
    ("audio/aac", &["aac"]),
    ("audio/webm", &["weba", "webm"]),
    ("application/pdf", &["pdf"]),
    ("application/zip", &["zip"]),
    ("text/plain", &["txt"]),
];

/// Choose a safe extension from bytes, then served and declared MIME, else bin.
pub fn detect_download_format(
    prefix: &[u8],
    served: Option<&str>,
    declared: Option<&str>,
) -> &'static str {
    use crate::media::metadata::{Format, format};
    // Image detection distinguishes AVIF from other ISO media containers.
    if let Ok(image) = image::guess_format(prefix) {
        return if image == image::ImageFormat::Pnm {
            "pnm"
        } else {
            image.extensions_str()[0]
        };
    }
    if let Some(format) = format(prefix) {
        return match format {
            Format::Jpeg => "jpg",
            Format::Png => "png",
            Format::Gif => "gif",
            Format::WebP => "webp",
            Format::Mp4 => "mp4",
            Format::WebM => "webm",
        };
    }
    [served, declared]
        .into_iter()
        .flatten()
        .find_map(|mime| {
            let mime = mime
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            DOWNLOAD_MIMES
                .iter()
                .find(|(m, _)| *m == mime)
                .map(|(_, extensions)| extensions[0])
        })
        .unwrap_or("bin")
}

/// Infer an allow-listed MIME from a filename extension for post metadata.
/// Downloads use `detect_download_format` on the response instead.
pub fn download_mime(extension: &str) -> Option<&'static str> {
    DOWNLOAD_MIMES
        .iter()
        .find(|(_, exts)| exts.iter().any(|ext| ext.eq_ignore_ascii_case(extension)))
        .map(|(mime, _)| *mime)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod format_tests {
    use super::*;

    #[test]
    fn download_formats_follow_bytes_before_either_mime() {
        for (prefix, extension) in [
            (b"\xff\xd8\xff".as_slice(), "jpg"),
            (b"\x89PNG\r\n\x1a\n".as_slice(), "png"),
            (b"GIF89a".as_slice(), "gif"),
            (b"RIFF\0\0\0\0WEBP".as_slice(), "webp"),
            (b"\0\0\0\x18ftypisom".as_slice(), "mp4"),
            (b"\x1a\x45\xdf\xa3".as_slice(), "webm"),
            (b"BM".as_slice(), "bmp"),
            (b"MM\0*".as_slice(), "tiff"),
            (b"II*\0".as_slice(), "tiff"),
            (b"DDS ".as_slice(), "dds"),
            (b"\0\0\x01\0".as_slice(), "ico"),
            (b"#?RADIANCE".as_slice(), "hdr"),
            (b"\x76\x2f\x31\x01".as_slice(), "exr"),
            (b"qoif".as_slice(), "qoi"),
            (b"P1".as_slice(), "pnm"),
            (b"P6".as_slice(), "pnm"),
            (b"farbfeld".as_slice(), "ff"),
            (b"\0\0\0\x20ftypavif".as_slice(), "avif"),
        ] {
            assert_eq!(
                detect_download_format(prefix, Some("image/jpeg"), Some("image/jpeg")),
                extension
            );
        }
    }

    #[test]
    fn download_formats_use_only_known_mimes_when_bytes_are_unknown() {
        for (mime, extensions) in DOWNLOAD_MIMES {
            assert_eq!(
                detect_download_format(b"unknown", Some(mime), None),
                extensions[0]
            );
            assert_eq!(
                detect_download_format(b"unknown", None, Some(mime)),
                extensions[0]
            );
        }
        assert_eq!(
            detect_download_format(b"unknown", Some(" IMAGE/PNG; x=1 "), Some("image/jpeg")),
            "png"
        );
        assert_eq!(
            detect_download_format(
                b"unknown",
                Some("application/octet-stream"),
                Some("image/webp")
            ),
            "webp"
        );
        assert_eq!(
            detect_download_format(b"MZ", Some("application/x-msdownload"), None),
            "bin"
        );
        assert_eq!(detect_download_format(b"", None, None), "bin");
    }
}
