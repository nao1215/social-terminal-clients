//! Collision-safe file creation and bounded streaming, without protocol policy.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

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
pub fn copy_within(from: &mut dyn Read, to: &mut dyn Write, limit: u64) -> Result<(), CopyError> {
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

fn candidate_path(dir: &Path, name: &str, i: usize) -> PathBuf {
    let (stem, ext) = name.rsplit_once('.').unwrap_or((name, ""));
    dir.join(match (i, ext.is_empty()) {
        (0, _) => name.to_string(),
        (i, true) => format!("{stem} ({i})"),
        (i, false) => format!("{stem} ({i}).{ext}"),
    })
}

/// Exclusively create `name`, then `stem (1).ext` through `stem (9999).ext`.
///
/// The caller supplies an existing directory and a safe single-component name;
/// this function does not sanitize names or create directories. Existing files,
/// directories and dangling symlinks are never overwritten. `write` runs once,
/// after creation, and may use [`copy_within`] or write an already bounded body.
/// On success the file is synced. On a returned write or sync error it is closed
/// before removal; both the original failure and any cleanup failure are kept.
pub fn create_unique_file(
    dir: &Path,
    name: &str,
    write: impl FnOnce(&mut File) -> Result<(), CopyError>,
) -> Result<PathBuf, FileError> {
    for i in 0..10_000 {
        let path = candidate_path(dir, name, i);
        let file = match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            // Windows refuses a name a directory holds with PermissionDenied
            // rather than AlreadyExists; it is taken all the same.
            Err(e)
                if e.kind() == io::ErrorKind::PermissionDenied
                    && std::fs::symlink_metadata(&path).is_ok() =>
            {
                continue;
            }
            Err(e) => {
                return Err(FileError::Failed {
                    path,
                    cause: CopyError::Write(e),
                    cleanup: None,
                });
            }
        };
        return finish_file(path, file, write, File::sync_all);
    }
    Err(FileError::NoAvailableName)
}

// Keep the sync operation injectable so its failure and cleanup are tested
// without depending on a full disk or a particular filesystem.
fn finish_file(
    path: PathBuf,
    mut file: File,
    write: impl FnOnce(&mut File) -> Result<(), CopyError>,
    sync: impl FnOnce(&File) -> io::Result<()>,
) -> Result<PathBuf, FileError> {
    let result = write(&mut file).and_then(|()| sync(&file).map_err(CopyError::Write));
    drop(file);
    if let Err(cause) = result {
        return Err(remove_partial_file(path, cause));
    }
    Ok(path)
}

fn remove_partial_file(path: PathBuf, cause: CopyError) -> FileError {
    let cleanup = match std::fs::remove_file(&path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Some(e),
        _ => None,
    };
    FileError::Failed {
        path,
        cause,
        cleanup,
    }
}

#[cfg(test)]
mod tests;
