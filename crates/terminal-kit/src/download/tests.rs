use super::*;

fn save(dir: &Path, name: &str, mut bytes: &[u8]) -> Result<PathBuf, FileError> {
    save_file(dir, name, |f| copy_within(&mut bytes, f, u64::MAX)).map(|saved| saved.path)
}

#[rstest::rstest]
#[case("a.jpg", "a-2.jpg", "a-3.jpg")]
#[case("a", "a-2", "a-3")]
#[case("a.tar.gz", "a.tar-2.gz", "a.tar-3.gz")]
#[case("a.", "a-2", "a-3")]
fn taken_names_are_preserved(#[case] name: &str, #[case] second: &str, #[case] third: &str) {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(
        save(dir.path(), name, b"old").unwrap(),
        dir.path().join(name)
    );
    std::fs::create_dir(dir.path().join(second)).unwrap();
    let saved = save(dir.path(), name, b"new").unwrap();
    assert_eq!(saved, dir.path().join(third));
    assert_eq!(std::fs::read(dir.path().join(name)).unwrap(), b"old");
    assert_eq!(std::fs::read(saved).unwrap(), b"new");
}

#[cfg(unix)]
#[test]
fn dangling_links_are_not_followed() {
    let dir = tempfile::tempdir().unwrap();
    let outside = dir.path().join("outside");
    std::os::unix::fs::symlink(&outside, dir.path().join("a.jpg")).unwrap();
    assert_eq!(
        save(dir.path(), "a.jpg", b"new").unwrap(),
        dir.path().join("a-2.jpg")
    );
    assert!(!outside.exists());
}

#[test]
fn concurrent_creators_get_distinct_files() {
    let dir = tempfile::tempdir().unwrap();
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..8)
            .map(|i| {
                let dir = dir.path();
                scope.spawn(move || {
                    let path = save(dir, "same.bin", &[i]).unwrap();
                    assert_eq!(std::fs::read(&path).unwrap(), [i]);
                    path
                })
            })
            .collect();
        let paths: std::collections::HashSet<_> =
            jobs.into_iter().map(|j| j.join().unwrap()).collect();
        assert_eq!(paths.len(), 8);
    });
}

#[test]
fn the_last_candidate_is_used_then_names_are_exhausted() {
    let dir = tempfile::tempdir().unwrap();
    File::create(dir.path().join("a")).unwrap();
    for i in 2..10_000 {
        File::create(dir.path().join(format!("a-{i}"))).unwrap();
    }
    assert_eq!(
        save(dir.path(), "a", b"last").unwrap(),
        dir.path().join("a-10000")
    );
    assert!(matches!(
        save(dir.path(), "a", b"different"),
        Err(FileError::NoAvailableName)
    ));
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 10_000);
}

#[test]
fn creation_failure_does_not_run_the_writer_or_remove_anything() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("file");
    std::fs::write(&parent, b"keep").unwrap();
    let error = save_file(&parent, "child", |_| panic!("must not write")).unwrap_err();
    assert!(
        matches!(error, FileError::Failed { cause: CopyError::Write(_), cleanup: None, path } if path == parent.join("child"))
    );
    assert_eq!(std::fs::read(parent).unwrap(), b"keep");
}

#[rstest::rstest]
#[case(0, 0)]
#[case(0, 1)]
#[case(1, 0)]
#[case(5, 5)]
#[case(6, 5)]
#[case(131073, 131072)]
#[case(131072, 131072)]
#[case(17, u64::MAX)]
fn copy_boundaries(#[case] size: usize, #[case] limit: u64) {
    let data = vec![42; size];
    let mut output = Vec::new();
    let result = copy_within(&mut data.as_slice(), &mut output, limit);
    if size as u64 <= limit {
        result.unwrap();
        assert_eq!(output, data);
    } else {
        assert!(matches!(result, Err(CopyError::Limit(n)) if n == limit));
        assert!(output.len() as u64 <= limit);
    }
}

struct InterruptedOnce<T>(T, bool);
impl<T: Read> Read for InterruptedOnce<T> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if std::mem::take(&mut self.1) {
            Err(io::ErrorKind::Interrupted.into())
        } else {
            self.0.read(buf)
        }
    }
}
impl<T: Write> Write for InterruptedOnce<T> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if std::mem::take(&mut self.1) {
            Err(io::ErrorKind::Interrupted.into())
        } else {
            self.0.write(&buf[..buf.len().min(2)])
        }
    }
    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

#[test]
fn interruptions_and_short_writes_preserve_the_body() {
    let mut source = InterruptedOnce(b"whole".as_slice(), true);
    let dir = tempfile::tempdir().unwrap();
    let saved = save_file(dir.path(), "short.bin", |file| {
        copy_within(&mut source, &mut InterruptedOnce(file, true), 5)
    })
    .unwrap();
    assert_eq!(std::fs::read(saved.path).unwrap(), b"whole");
}

struct BrokenReader;
impl Read for BrokenReader {
    fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
        Err(io::Error::other("cut"))
    }
}

#[test]
fn failed_reads_writes_and_limits_remove_partial_files_and_allow_retry() {
    let dir = tempfile::tempdir().unwrap();
    for failure in 0..3 {
        let error = save_file(dir.path(), "a.jpg", |f| {
            f.write_all(b"half").map_err(CopyError::Write)?;
            match failure {
                0 => copy_within(&mut BrokenReader, f, 5),
                1 => copy_within(&mut b"xx".as_slice(), f, 1),
                _ => copy_within(&mut b"xx".as_slice(), &mut [].as_mut_slice(), 5),
            }
        })
        .unwrap_err();
        let FileError::Failed {
            path,
            cause,
            cleanup,
        } = error
        else {
            panic!("wrong error")
        };
        assert_eq!(path, dir.path().join("a.jpg"));
        assert!(cleanup.is_none());
        match failure {
            0 => assert!(matches!(cause, CopyError::Read(e) if e.to_string() == "cut")),
            1 => assert!(matches!(cause, CopyError::Limit(1))),
            _ => assert!(
                matches!(cause, CopyError::Write(e) if e.kind() == io::ErrorKind::WriteZero)
            ),
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }
    assert_eq!(
        save(dir.path(), "a.jpg", b"whole").unwrap(),
        dir.path().join("a.jpg")
    );
}

#[test]
fn sync_failure_removes_the_file() {
    let dir = tempfile::tempdir().unwrap();
    let error = save_file_with_sync(
        dir.path(),
        "a",
        |f| f.write_all(b"whole").map_err(CopyError::Write),
        |_| Err(io::Error::other("sync failed")),
    )
    .unwrap_err();
    assert!(
        matches!(error, FileError::Failed { cause: CopyError::Write(e), cleanup: None, .. } if e.to_string() == "sync failed")
    );
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
}

#[test]
fn cleanup_failure_keeps_the_path_and_original_cause() {
    let dir = tempfile::tempdir().unwrap();
    let mut leftover = PathBuf::new();
    let error = save_file_with_sync(
        dir.path(),
        "a",
        |f| f.write_all(b"whole").map_err(CopyError::Write),
        |temp| {
            leftover = temp.path().to_owned();
            // Renaming works with an open handle on Windows too. A directory
            // at the temporary path forces cleanup to fail on every platform.
            std::fs::rename(&leftover, dir.path().join("moved"))?;
            std::fs::create_dir(&leftover)?;
            Err(io::Error::other("sync failed"))
        },
    )
    .unwrap_err();
    assert!(
        matches!(error, FileError::Failed { path, cause: CopyError::Write(e), cleanup: Some(_) }
        if path == leftover && e.to_string() == "sync failed")
    );
    assert!(leftover.is_dir());
    assert!(!dir.path().join("a").exists());
}

#[test]
fn a_missing_partial_file_does_not_mask_the_original_error() {
    let dir = tempfile::tempdir().unwrap();
    let error = save_file_with_sync(
        dir.path(),
        "a",
        |_| Ok(()),
        |temp| {
            std::fs::rename(temp.path(), dir.path().join("moved"))?;
            Err(io::Error::other("sync failed"))
        },
    )
    .unwrap_err();
    assert!(
        matches!(error, FileError::Failed { cause: CopyError::Write(e), cleanup: None, .. }
        if e.to_string() == "sync failed")
    );
    assert!(!dir.path().join("a").exists());
}

#[test]
fn sync_runs_after_the_writer_and_is_skipped_after_failure() {
    let dir = tempfile::tempdir().unwrap();
    let called = std::cell::Cell::new(false);
    save_file_with_sync(
        dir.path(),
        "a",
        |f| f.write_all(b"whole").map_err(CopyError::Write),
        |temp| {
            assert_eq!(temp.as_file().metadata()?.len(), 5);
            assert!(!dir.path().join("a").exists());
            called.set(true);
            temp.as_file().sync_all()
        },
    )
    .unwrap();
    assert!(called.get());
    let error = save_file_with_sync(
        dir.path(),
        "a",
        |_| Err(CopyError::Read(io::Error::other("cut"))),
        |_| panic!("must not sync after a failed transfer"),
    )
    .unwrap_err();
    assert!(matches!(
        error,
        FileError::Failed {
            cause: CopyError::Read(_),
            cleanup: None,
            ..
        }
    ));
    assert_eq!(std::fs::read(dir.path().join("a")).unwrap(), b"whole");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn identical_downloads_reuse_the_original_and_numbered_files() {
    let dir = tempfile::tempdir().unwrap();
    let save = |bytes: &[u8]| {
        save_file(dir.path(), "alice-post-1.png", |f| {
            f.write_all(bytes).map_err(CopyError::Write)
        })
        .unwrap()
    };
    let first = save(b"original");
    assert!(!first.existing);
    let again = save(b"original");
    assert!(again.existing);
    assert_eq!(again.path, first.path);
    let second = save(b"different");
    assert_eq!(second.path, dir.path().join("alice-post-1-2.png"));
    let third = save(b"third");
    assert_eq!(third.path, dir.path().join("alice-post-1-3.png"));
    assert_eq!(save(b"different").path, second.path);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
}

#[test]
fn post_names_are_bounded_safe_ascii() {
    assert_eq!(post_stem("alice.test", "p1"), "alice.test-p1");
    assert_eq!(post_stem("alice@remote.test", "42"), "alice_remote.test-42");
    assert_eq!(post_stem("../写真", "../"), "author-post");
    assert!(!post_stem("CON", "1").starts_with("CON."));
    assert!(post_stem(&"a".repeat(300), &"b".repeat(300)).len() <= 201);
}

#[test]
fn completed_downloads_are_published_once_under_concurrency() {
    let dir = tempfile::tempdir().unwrap();
    let barrier = std::sync::Barrier::new(8);
    std::thread::scope(|scope| {
        let jobs: Vec<_> = (0..8)
            .map(|_| {
                let barrier = &barrier;
                let dir = dir.path();
                scope.spawn(move || {
                    save_file(dir, "same.bin", |f| {
                        barrier.wait();
                        f.write_all(&[42; 131_073]).map_err(CopyError::Write)
                    })
                    .unwrap()
                })
            })
            .collect();
        let saved: Vec<_> = jobs.into_iter().map(|job| job.join().unwrap()).collect();
        assert_eq!(saved.iter().filter(|s| !s.existing).count(), 1);
        assert!(saved.iter().all(|s| s.path == dir.path().join("same.bin")));
    });
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn failed_downloads_leave_existing_content_and_no_temporary_file() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a.bin"), b"old").unwrap();
    let error = save_file(dir.path(), "a.bin", |f| {
        f.write_all(b"partial").map_err(CopyError::Write)?;
        Err(CopyError::Limit(7))
    })
    .unwrap_err();
    assert!(matches!(
        error,
        FileError::Failed {
            cause: CopyError::Limit(7),
            cleanup: None,
            ..
        }
    ));
    assert_eq!(std::fs::read(dir.path().join("a.bin")).unwrap(), b"old");
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[cfg(unix)]
#[test]
fn deduplication_never_reuses_a_symlink_or_directory() {
    let dir = tempfile::tempdir().unwrap();
    let outside = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(outside.path(), b"same").unwrap();
    std::os::unix::fs::symlink(outside.path(), dir.path().join("a.png")).unwrap();
    std::fs::create_dir(dir.path().join("a-2.png")).unwrap();
    let result = save_file(dir.path(), "a.png", |f| {
        f.write_all(b"same").map_err(CopyError::Write)
    })
    .unwrap();
    assert_eq!(result.path, dir.path().join("a-3.png"));
    assert!(!result.existing);
    assert_eq!(std::fs::read(outside.path()).unwrap(), b"same");
}

#[test]
fn streamed_format_detection_preserves_prefix_and_limit() {
    let dir = tempfile::tempdir().unwrap();
    let mut data = b"RIFF\0\0\0\0WEBP".to_vec();
    data.extend(vec![42; 4096]);
    let saved = save_download(
        dir.path(),
        "picture",
        &mut data.as_slice(),
        data.len() as u64,
        Some("image/jpeg"),
        Some("image/jpeg"),
    )
    .unwrap();
    assert_eq!(saved.path, dir.path().join("picture.webp"));
    assert_eq!(std::fs::read(saved.path).unwrap(), data);
    for limit in [1, 512, data.len() as u64 - 1] {
        let error = save_download(
            dir.path(),
            "too-large",
            &mut data.as_slice(),
            limit,
            None,
            None,
        )
        .unwrap_err();
        assert!(matches!(
            error,
            FileError::Failed {
                cause: CopyError::Limit(_),
                ..
            }
        ));
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
