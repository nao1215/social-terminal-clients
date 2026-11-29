//! Shared account identity, private storage and migration for server clients.
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs, io,
    marker::PhantomData,
    path::{Path, PathBuf},
};

/// Identity fields of a saved login, independent of its token format.
pub trait Identity {
    /// Server authority, including a port when present.
    fn host(&self) -> &str;
    /// Stable account ID assigned by that server.
    fn id(&self) -> &str;
    /// Username accepted by the account selector.
    fn username(&self) -> &str;
    /// Unambiguous storage key with escaped components.
    fn key(&self) -> String {
        format!(
            "{}_{}",
            component(&self.host().to_ascii_lowercase()),
            component(self.id())
        )
    }
}

fn component(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-') {
                char::from(b).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// Refuse a symlink at `path` itself, including a dangling one.
///
/// Only the store's own entries are checked: the configuration directory and
/// its ancestors may be links (macOS `/var`, a linked home or dotfiles).
pub(crate) fn check_path(path: &Path) -> io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => Err(io::Error::other(format!(
            "refusing symlink {}",
            path.display()
        ))),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

/// Create an owner-only directory. The configuration root may be a link;
/// the store's own `accounts` directory is checked by its callers.
pub(crate) fn private_dir(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

fn read(path: &Path) -> io::Result<Option<Vec<u8>>> {
    check_path(path)?;
    match fs::read(path) {
        Ok(v) => Ok(Some(v)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io::Error::new(
            e.kind(),
            format!("cannot read {}: {e}", path.display()),
        )),
    }
}
fn parse<T: DeserializeOwned>(path: &Path, data: &[u8]) -> io::Result<T> {
    serde_json::from_slice(data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data)).map_err(|e| {
        io::Error::other(format!(
            "{} is not a valid login file (line {}, column {})",
            path.display(),
            e.line(),
            e.column()
        ))
    })
}
fn write(path: &Path, data: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent().filter(|p| p.ends_with("accounts")) {
        check_path(parent)?;
    }
    check_path(path)?;
    check_path(&path.with_extension(format!("json.{}.tmp", std::process::id())))?;
    crate::paths::write_private(path, data)
}

/// A store whose session format stays owned by its client.
pub struct Store<'a, S> {
    dir: &'a Path,
    session: PhantomData<S>,
}
impl<'a, S: Identity + Serialize + DeserializeOwned> Store<'a, S> {
    /// Open lazily; no files are read until an operation is requested.
    pub fn new(dir: &'a Path) -> Self {
        Self {
            dir,
            session: PhantomData,
        }
    }
    /// File of a stable storage key.
    pub fn path(&self, key: &str) -> PathBuf {
        self.dir.join("accounts").join(format!("{key}.json"))
    }
    fn files(&self) -> io::Result<Vec<PathBuf>> {
        let dir = self.dir.join("accounts");
        check_path(&dir)?;
        let entries = match fs::read_dir(dir) {
            Ok(e) => e,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(vec![]),
            Err(e) => return Err(e),
        };
        let mut files = Vec::new();
        for entry in entries {
            let p = entry?.path();
            check_path(&p)?;
            if p.extension().is_some_and(|s| s == "json") {
                files.push(p);
            }
        }
        files.sort();
        Ok(files)
    }
    fn current_value(&self) -> io::Result<serde_json::Value> {
        let p = self.dir.join("accounts.json");
        Ok(read(&p)?
            .and_then(|d| parse(&p, &d).ok())
            .unwrap_or_else(|| serde_json::json!({})))
    }
    /// Saved selector, even when a damaged login must be removed.
    pub fn current_key(&self) -> io::Result<Option<String>> {
        Ok(self.current_value()?["current"]
            .as_str()
            .map(str::to_string))
    }
    fn write_current(&self, key: Option<&str>) -> io::Result<()> {
        let mut v = self.current_value()?;
        v["current"] = key.into();
        private_dir(self.dir)?;
        write(
            &self.dir.join("accounts.json"),
            &serde_json::to_vec_pretty(&v)?,
        )
    }
    /// List and migrate legacy host files, preserving their bytes exactly.
    /// A conflicting destination is an error; neither token is overwritten.
    pub fn list(&self) -> io::Result<Vec<S>> {
        let mut all = Vec::new();
        for path in self.files()? {
            let Some(data) = read(&path)? else { continue };
            let s: S = parse(&path, &data)?;
            let key = s.key();
            let dest = self.path(&key);
            if path != dest {
                if let Some(existing) = read(&dest)? {
                    if existing != data {
                        return Err(io::Error::other(format!(
                            "conflicting login migration at {}",
                            dest.display()
                        )));
                    }
                } else {
                    private_dir(self.dir)?;
                    check_path(&self.dir.join("accounts"))?;
                    private_dir(&self.dir.join("accounts"))?;
                    write(&dest, &data)?;
                }
                if self
                    .current_key()?
                    .is_some_and(|c| c.eq_ignore_ascii_case(s.host()))
                {
                    self.write_current(Some(&key))?;
                }
                fs::remove_file(&path)?;
            }
            if !all.iter().any(|a: &S| a.key() == key) {
                all.push(s);
            }
        }
        all.sort_by_key(Identity::key);
        Ok(all)
    }
    /// Resolve a key, @username@host, or a legacy host selector.
    /// Host selectors prefer the current account, otherwise must be unique.
    pub fn find(&self, selector: &str) -> io::Result<Option<S>> {
        let all = self.list()?;
        let selector = selector.strip_prefix('@').unwrap_or(selector);
        let mut matches: Vec<S> = all
            .into_iter()
            .filter(|s| {
                s.key() == selector
                    || format!("{}@{}", s.username(), s.host()).eq_ignore_ascii_case(selector)
                    || s.host().eq_ignore_ascii_case(selector)
            })
            .collect();
        if matches.len() > 1 {
            let current = self.current_key()?;
            if let Some(i) = matches
                .iter()
                .position(|s| current.as_deref() == Some(&s.key()))
            {
                return Ok(Some(matches.remove(i)));
            }
            return Err(io::Error::other(
                "several accounts match; select @user@host",
            ));
        }
        Ok(matches.pop())
    }
    /// Current account, falling back to the first saved account.
    pub fn current(&self) -> io::Result<Option<S>> {
        let all = self.list()?;
        let current = self.current_key()?;
        let mut all = all.into_iter();
        let first = all.next();
        if first.as_ref().is_some_and(|s| Some(s.key()) == current) {
            return Ok(first);
        }
        Ok(all.find(|s| Some(s.key()) == current).or(first))
    }
    /// Save only this identity and select it.
    pub fn save(&self, s: &S) -> io::Result<()> {
        self.list()?;
        private_dir(self.dir)?;
        check_path(&self.dir.join("accounts"))?;
        private_dir(&self.dir.join("accounts"))?;
        write(&self.path(&s.key()), &serde_json::to_vec_pretty(s)?)?;
        self.write_current(Some(&s.key()))
    }
    /// Persist a resolved selection.
    pub fn select(&self, selector: &str) -> io::Result<()> {
        let s = self
            .find(selector)?
            .ok_or_else(|| io::Error::other("no saved account matches"))?;
        self.write_current(Some(&s.key()))
    }
    /// Remove one account and select a remaining account if necessary.
    pub fn remove(&self, selector: &str) -> io::Result<bool> {
        let Some(s) = self.find(selector)? else {
            return Ok(false);
        };
        fs::remove_file(self.path(&s.key()))?;
        if self.current_key()?.as_deref() == Some(&s.key()) {
            let next = self.list()?.into_iter().next();
            self.write_current(next.as_ref().map(Identity::key).as_deref())?;
        }
        Ok(true)
    }
    /// Remove every login, including unreadable JSON files.
    pub fn remove_all(&self) -> io::Result<Vec<(Option<S>, String)>> {
        let mut gone = Vec::new();
        for path in self.files()? {
            let s: Option<S> = read(&path)?.and_then(|d| parse(&path, &d).ok());
            let host = s.as_ref().map_or_else(
                || {
                    path.file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                },
                |s| s.host().to_string(),
            );
            fs::remove_file(&path)?;
            gone.push((s, host));
        }
        if !gone.is_empty() || self.dir.join("accounts.json").exists() {
            self.write_current(None)?;
        }
        gone.sort_by(|a, b| a.1.cmp(&b.1));
        Ok(gone)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    #[derive(Debug, Serialize, Deserialize, PartialEq)]
    struct Login {
        host: String,
        id: String,
        username: String,
        token: String,
    }
    impl Identity for Login {
        fn host(&self) -> &str {
            &self.host
        }
        fn id(&self) -> &str {
            &self.id
        }
        fn username(&self) -> &str {
            &self.username
        }
    }
    fn login(id: &str) -> Login {
        Login {
            host: "127.0.0.1:8".into(),
            id: id.into(),
            username: id.into(),
            token: format!("fake-{id}"),
        }
    }
    #[test]
    fn same_server_accounts_select_and_logout_independently() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        store.save(&login("alice")).unwrap();
        store.save(&login("bob")).unwrap();
        assert_eq!(store.list().unwrap().len(), 2);
        assert_eq!(store.current().unwrap(), Some(login("bob")));
        assert_eq!(
            store.find("@alice@127.0.0.1:8").unwrap(),
            Some(login("alice"))
        );
        assert_eq!(store.current().unwrap(), Some(login("bob")));
        store.select("@alice@127.0.0.1:8").unwrap();
        assert_eq!(store.find("127.0.0.1:8").unwrap(), Some(login("alice")));
        store.remove("@alice@127.0.0.1:8").unwrap();
        assert_eq!(store.current().unwrap(), Some(login("bob")));
        assert_eq!(store.list().unwrap(), vec![login("bob")]);
    }
    #[test]
    fn keys_escape_separators_and_keep_id_case() {
        assert_eq!(login("../A_b%").key(), "127.0.0.1%3A8_..%2FA%5Fb%25");
        assert_ne!(login("A").key(), login("a").key());
        assert_ne!(login("a_b").key(), login("a%5Fb").key());
    }
    #[test]
    fn legacy_and_mixed_layouts_preserve_bytes_and_current() {
        for mixed in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let store = Store::new(dir.path());
            if mixed {
                store.save(&login("bob")).unwrap();
            }
            private_dir(&dir.path().join("accounts")).unwrap();
            let old = dir.path().join("accounts/127.0.0.1_8.json");
            let mut raw = serde_json::to_value(login("alice")).unwrap();
            raw["future"] = "preserve me".into();
            let bytes = serde_json::to_vec_pretty(&raw).unwrap();
            fs::write(&old, &bytes).unwrap();
            fs::write(
                dir.path().join("accounts.json"),
                br#"{"current":"127.0.0.1:8","future":true}"#,
            )
            .unwrap();
            assert_eq!(store.current().unwrap(), Some(login("alice")));
            assert!(!old.exists());
            assert_eq!(fs::read(store.path(&login("alice").key())).unwrap(), bytes);
            assert_eq!(store.list().unwrap().len(), if mixed { 2 } else { 1 });
            assert_eq!(store.current_value().unwrap()["future"], true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                for (path, mode) in [
                    (store.path(&login("alice").key()), 0o600),
                    (dir.path().join("accounts"), 0o700),
                    (dir.path().to_path_buf(), 0o700),
                ] {
                    assert_eq!(
                        fs::metadata(path).unwrap().permissions().mode() & 0o777,
                        mode
                    );
                }
            }
        }
    }
    #[test]
    fn conflicting_migration_keeps_both_tokens() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(dir.path());
        let a = login("alice");
        store.save(&a).unwrap();
        let mut old = login("alice");
        old.token = "older-token".into();
        let path = dir.path().join("accounts/127.0.0.1_8.json");
        fs::write(&path, serde_json::to_vec(&old).unwrap()).unwrap();
        assert!(store.list().is_err());
        assert_eq!(
            parse::<Login>(&path, &fs::read(&path).unwrap()).unwrap(),
            old
        );
        let dest = store.path(&a.key());
        assert_eq!(parse::<Login>(&dest, &fs::read(&dest).unwrap()).unwrap(), a);
    }
    #[cfg(unix)]
    #[test]
    fn a_linked_configuration_directory_and_linked_ancestors_are_used() {
        // macOS keeps temporary directories under the /var link, and many
        // people link their configuration directory from a dotfiles checkout.
        use std::os::unix::fs::symlink;
        let real = tempfile::tempdir().unwrap();
        let links = tempfile::tempdir().unwrap();
        symlink(real.path(), links.path().join("parent")).unwrap();
        fs::create_dir(real.path().join("target")).unwrap();
        symlink(
            links.path().join("parent/target"),
            links.path().join("config"),
        )
        .unwrap();
        let dir = links.path().join("config");
        let store = Store::<Login>::new(&dir);
        let a = login("alice");
        store.save(&a).unwrap();
        assert_eq!(store.list().unwrap(), vec![a]);
        assert!(real.path().join("target/accounts.json").exists());
    }
    #[cfg(unix)]
    #[test]
    fn symlinks_in_legacy_destination_current_directory_and_temporary_file_are_refused() {
        use std::os::unix::fs::symlink;
        for target in [
            "accounts",
            "legacy",
            "destination",
            "accounts.json",
            "temporary",
        ] {
            let dir = tempfile::tempdir().unwrap();
            let outside = tempfile::tempdir().unwrap();
            let store = Store::<Login>::new(dir.path());
            let a = login("alice");
            let bytes = serde_json::to_vec(&a).unwrap();
            fs::write(outside.path().join("secret"), &bytes).unwrap();
            if target == "accounts" {
                symlink(outside.path(), dir.path().join("accounts")).unwrap();
            } else {
                private_dir(&dir.path().join("accounts")).unwrap();
                let dest = store.path(&a.key());
                let path = match target {
                    "legacy" => dir.path().join("accounts/127.0.0.1_8.json"),
                    "destination" => dest,
                    "temporary" => dest.with_extension(format!("json.{}.tmp", std::process::id())),
                    _ => dir.path().join("accounts.json"),
                };
                symlink(outside.path().join("secret"), path).unwrap();
            }
            assert!(store.save(&a).is_err(), "{target}");
            assert_eq!(fs::read(outside.path().join("secret")).unwrap(), bytes);
        }
    }
}
