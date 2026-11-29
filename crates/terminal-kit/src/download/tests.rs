use super::*;

fn save(dir: &Path, name: &str, mut bytes: &[u8]) -> Result<PathBuf, FileError> {
    create_unique_file(dir, name, |f| copy_within(&mut bytes, f, u64::MAX))
}

#[rstest::rstest]
#[case("a.jpg", "a (1).jpg", "a (2).jpg")]
#[case("a", "a (1)", "a (2)")]
#[case("a.tar.gz", "a.tar (1).gz", "a.tar (2).gz")]
#[case("a.", "a (1)", "a (2)")]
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
        dir.path().join("a (1).jpg")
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
    for i in 0..9999 {
        File::create(candidate_path(dir.path(), "a", i)).unwrap();
    }
    assert_eq!(
        save(dir.path(), "a", b"last").unwrap(),
        dir.path().join("a (9999)")
    );
    assert!(matches!(
        create_unique_file(dir.path(), "a", |_| panic!("must not write")),
        Err(FileError::NoAvailableName)
    ));
}

#[test]
fn creation_failure_does_not_run_the_writer_or_remove_anything() {
    let dir = tempfile::tempdir().unwrap();
    let parent = dir.path().join("file");
    std::fs::write(&parent, b"keep").unwrap();
    let error = create_unique_file(&parent, "child", |_| panic!("must not write")).unwrap_err();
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
    let mut destination = InterruptedOnce(Vec::new(), true);
    copy_within(&mut source, &mut destination, 5).unwrap();
    assert_eq!(destination.0, b"whole");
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
        let error = create_unique_file(dir.path(), "a.jpg", |f| {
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
    let path = dir.path().join("a");
    let file = File::create(&path).unwrap();
    let error = finish_file(
        path.clone(),
        file,
        |f| f.write_all(b"whole").map_err(CopyError::Write),
        |_| Err(io::Error::other("sync failed")),
    )
    .unwrap_err();
    assert!(
        matches!(error, FileError::Failed { cause: CopyError::Write(e), cleanup: None, .. } if e.to_string() == "sync failed")
    );
    assert!(!path.exists());
}

// A directory makes removal fail without depending on permissions or uid.
#[test]
fn cleanup_failure_keeps_the_path_and_original_cause() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a");
    std::fs::create_dir(&path).unwrap();
    let error = remove_partial_file(path.clone(), CopyError::Read(io::Error::other("cut")));
    assert!(
        matches!(error, FileError::Failed { path: left, cause: CopyError::Read(e), cleanup: Some(_) }
        if left == path && e.to_string() == "cut")
    );
    assert!(path.is_dir());
}

#[test]
fn a_missing_partial_file_does_not_mask_the_original_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gone");
    let error = remove_partial_file(path.clone(), CopyError::Limit(5));
    assert!(
        matches!(error, FileError::Failed { path: left, cause: CopyError::Limit(5), cleanup: None } if left == path)
    );
}

#[test]
fn sync_runs_after_the_writer_and_is_skipped_after_failure() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a");
    let file = File::create(&path).unwrap();
    let called = std::cell::Cell::new(false);
    finish_file(
        path.clone(),
        file,
        |f| f.write_all(b"whole").map_err(CopyError::Write),
        |f| {
            assert_eq!(f.metadata()?.len(), 5);
            called.set(true);
            f.sync_all()
        },
    )
    .unwrap();
    assert!(called.get());
    let file = File::create(&path).unwrap();
    let error = finish_file(
        path,
        file,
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
}
