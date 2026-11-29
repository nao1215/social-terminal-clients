//! Where mstdn keeps its logins on disk, as msky and bsky keep theirs.
//!
//! The files are in the config directory: `$MSTDN_CONFIG_DIR` when set,
//! otherwise `<platform config dir>/mstdn` (`$XDG_CONFIG_HOME/mstdn` or
//! `~/.config/mstdn` on Linux, `~/Library/Application Support/mstdn` on
//! macOS, `%APPDATA%\mstdn` on Windows).
//!
//! - `accounts/<escaped-host>_<escaped-user-id>.json` holds the access token of the account logged in
//!   on that server, so it is written with owner-only permissions on Unix.
//!   Several accounts on one server have separate files.
//! - `accounts.json` names the storage key of the account in use. No secrets.
//! - `apps/<host>.json` holds the client ID and secret the server gave mstdn
//!   when it registered (`POST /api/v1/apps`), owner-only too: the next
//!   login on that server uses them again rather than registering anew.
//! - `settings.json` holds what the full-screen client keeps between runs:
//!   the theme. No secrets.
//!
//! `mstdn logout` removes the selected account's file; its app stays.

use terminal_kit::accounts::Identity;
use terminal_kit::paths::write_private;

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Environment variable that overrides the config directory.
pub(crate) const CONFIG_DIR_ENV: &str = "MSTDN_CONFIG_DIR";

/// Environment variable holding an access token to use instead of the
/// saved logins: one made in the server's settings (Preferences,
/// Development), for a run with no one at the keyboard, such as a CI job.
pub(crate) const TOKEN_ENV: &str = "MSTDN_TOKEN";

/// The token `MSTDN_TOKEN` holds, if it holds one.
pub(crate) fn env_token() -> Option<String> {
    std::env::var(TOKEN_ENV)
        .ok()
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
}

#[cfg(test)]
const ACCOUNTS_FILE: &str = "accounts.json";
const APPS_DIR: &str = "apps";
const SETTINGS_FILE: &str = "settings.json";

/// What the full-screen client keeps between runs, in `settings.json`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub(crate) struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check_new_posts: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouse: Option<bool>,
    /// Silent playback of the selected timeline video on kitty.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_video: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download_dir: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser: Option<String>,
    /// Column sources, separated by account.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub decks: std::collections::BTreeMap<String, Vec<crate::tui::columns::Source>>,
    /// The theme `T` chose, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Preferred display language, before the locale.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// Keys a newer version wrote, kept on saving.
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}

/// An account logged in on one server. Its `Debug` leaves the token out.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Session {
    /// The server's origin, `https://mastodon.social`, as `normalize_host`
    /// puts it.
    pub service: String,
    /// The account's ID on that server.
    pub user_id: String,
    /// The account's name at login time.
    pub username: String,
    /// The access token the server gave.
    pub token: String,
    /// The scopes the token was given, as the server said them.
    #[serde(default)]
    pub scopes: Vec<String>,
}

impl std::fmt::Debug for Session {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Session")
            .field("service", &self.service)
            .field("user_id", &self.user_id)
            .field("username", &self.username)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

impl Session {
    pub(crate) fn key(&self) -> String {
        Identity::key(self)
    }
    /// The server's host (and port), as an account's `@name@host` is written.
    pub(crate) fn host(&self) -> &str {
        crate::api::authority(&self.service)
    }

    /// Whether the token may do `scope` (`write:statuses`): it was given
    /// the scope itself, or the whole of `write` or `read` it is part of.
    pub(crate) fn allows(&self, scope: &str) -> bool {
        let top = scope.split(':').next().unwrap_or(scope);
        self.scopes.iter().any(|s| s == scope || s == top)
    }
}

/// The app mstdn registered on one server. Its `Debug` leaves the secret out.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct App {
    /// The server's origin.
    pub service: String,
    pub client_id: String,
    pub client_secret: String,
    /// The addresses the app was registered to send the code back to.
    #[serde(default)]
    pub redirect_uris: Vec<String>,
    /// The scopes it was registered with.
    #[serde(default)]
    pub scopes: String,
}

impl std::fmt::Debug for App {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("App")
            .field("service", &self.service)
            .field("client_id", &self.client_id)
            .field("redirect_uris", &self.redirect_uris)
            .field("scopes", &self.scopes)
            .finish_non_exhaustive()
    }
}

/// The config directory from the environment.
pub(crate) fn config_dir() -> Result<PathBuf> {
    terminal_kit::paths::resolve_app_dir(
        std::env::var_os(CONFIG_DIR_ENV).as_deref(),
        dirs::config_dir().as_deref(),
        "mstdn",
    )
    .ok_or_else(|| {
        Error::io("cannot determine the config directory")
            .with_hint(format!("set {CONFIG_DIR_ENV} to a writable directory"))
    })
}

/// The accounts logged in from one config directory: a file per identity
/// under `accounts/`, `accounts.json` naming the one in use, and the apps
/// registered under `apps/`.
#[derive(Debug, Clone)]
pub(crate) struct AccountStore {
    dir: PathBuf,
}

impl AccountStore {
    fn logins(&self) -> terminal_kit::accounts::Store<'_, Session> {
        terminal_kit::accounts::Store::new(&self.dir)
    }
    fn storage_error(e: std::io::Error) -> Error {
        Error::io(e.to_string())
            .with_hint("run `mstdn logout --all` to discard it and log in again")
    }

    /// The accounts of the config directory `dir`; nothing is touched
    /// until a read or write.
    pub(crate) fn open(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// The file of an account storage key.
    #[cfg(test)]
    fn path_for(&self, key: &str) -> PathBuf {
        self.logins().path(key)
    }

    /// The file of the app registered on `host`.
    fn app_path(&self, host: &str) -> PathBuf {
        self.dir
            .join(APPS_DIR)
            .join(format!("{}.json", file_stem(&host.to_ascii_lowercase())))
    }

    /// Resolve a storage key, @user@host, or a legacy host selector.
    pub(crate) fn find(&self, selector: &str) -> Result<Option<Session>> {
        self.logins().find(selector).map_err(Self::storage_error)
    }

    /// Every account, by host.
    pub(crate) fn list(&self) -> Result<Vec<Session>> {
        self.logins().list().map_err(Self::storage_error)
    }

    /// The account in use: the one `accounts.json` names, else the first.
    pub(crate) fn current(&self) -> Result<Option<Session>> {
        self.logins().current().map_err(Self::storage_error)
    }

    /// Save an account, making it the one in use.
    pub(crate) fn save(&self, session: &Session) -> Result<()> {
        self.logins().save(session).map_err(Self::storage_error)
    }

    /// The app registered on `host`, if one is saved and can be read. One
    /// that cannot is registered again, so it is not an error.
    pub(crate) fn app(&self, host: &str) -> Option<App> {
        load(&self.app_path(host), "app").ok().flatten()
    }

    /// Save the app registered on its server.
    pub(crate) fn save_app(&self, app: &App) -> Result<()> {
        save_json(&self.app_path(crate::api::authority(&app.service)), app)
    }

    /// Forget the app registered on `host`: the server no longer knows it.
    pub(crate) fn remove_app(&self, host: &str) -> Result<()> {
        remove_file(&self.app_path(host)).map(drop)
    }

    /// Make the selected account the one in use, as `mstdn accounts --use`
    /// does.
    pub(crate) fn set_current(&self, selector: &str) -> Result<()> {
        self.logins().select(selector).map_err(Self::storage_error)
    }

    /// The storage key `accounts.json` names as current, without reading
    /// its account's file.
    pub(crate) fn current_host(&self) -> Option<String> {
        self.logins().current_key().ok().flatten()
    }

    /// Remove the selected account. If current, select a remaining account.
    /// Returns whether there was a file.
    pub(crate) fn remove(&self, selector: &str) -> Result<bool> {
        self.logins().remove(selector).map_err(Self::storage_error)
    }

    /// Log every account out, one whose file cannot be read too (that is
    /// the way out of it). Each is returned with its host, by host; one that
    /// could not be read is named by its file.
    pub(crate) fn remove_all(&self) -> Result<Vec<(Option<Session>, String)>> {
        self.logins().remove_all().map_err(Self::storage_error)
    }

    /// The settings kept, the defaults when there are none.
    pub(crate) fn settings(&self) -> Result<Settings> {
        load(&self.dir.join(SETTINGS_FILE), "settings").map(Option::unwrap_or_default)
    }

    /// Keep `settings` for the next run.
    pub(crate) fn save_settings(&self, settings: &Settings) -> Result<()> {
        save_json(&self.dir.join(SETTINGS_FILE), settings)
    }
}

/// Write `v` as JSON to `path`, owner-only, whole or not at all, making
/// its folder first.
fn save_json(path: &Path, v: &impl Serialize) -> Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)
            .map_err(|e| Error::io(format!("cannot create {}: {e}", dir.display())))?;
    }
    let mut json = serde_json::to_vec_pretty(v)
        .map_err(|e| Error::io(format!("cannot write {}: {e}", path.display())))?;
    json.push(b'\n');
    write_private(path, &json)
        .map_err(|e| Error::io(format!("cannot write {}: {e}", path.display())))
}

/// What is saved in `path` (a `what` file); `Ok(None)` when there is none.
fn load<T: serde::de::DeserializeOwned>(path: &Path, what: &str) -> Result<Option<T>> {
    let data = match fs::read(path) {
        Ok(data) => data,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(Error::io(format!("cannot read {}: {e}", path.display()))),
    };
    // The parser's message can quote the file, token and all: only where it
    // went wrong is said.
    serde_json::from_slice(without_bom(&data))
        .map(Some)
        .map_err(|e| {
            Error::io(format!(
                "{} is not a valid {what} file (line {}, column {})",
                path.display(),
                e.line(),
                e.column()
            ))
            .with_hint("run `mstdn logout --all` to discard it and log in again")
        })
}

/// Remove `path`; whether it was there.
fn remove_file(path: &Path) -> Result<bool> {
    match fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(Error::io(format!("cannot remove {}: {e}", path.display()))),
    }
}

fn without_bom(data: &[u8]) -> &[u8] {
    data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data)
}

/// A host as a file name on every system: `127.0.0.1:8080` has a colon,
/// which Windows does not allow.
fn file_stem(host: &str) -> String {
    host.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '.') {
                c
            } else {
                '_'
            }
        })
        .collect()
}

impl terminal_kit::accounts::Identity for Session {
    fn host(&self) -> &str {
        self.host()
    }
    fn id(&self) -> &str {
        &self.user_id
    }
    fn username(&self) -> &str {
        &self.username
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A throwaway value in the place of a token; no server gave it.
    const FAKE: &str = "fake-token-for-tests";

    fn kept(service: &str, name: &str) -> Session {
        Session {
            service: service.into(),
            user_id: format!("id-{name}"),
            username: name.into(),
            token: format!("{FAKE}-{name}"),
            scopes: vec!["read".into(), "write".into()],
        }
    }

    // Printed with {:?}, a session must not show its token, nor an app
    // its secret.
    #[test]
    fn a_session_or_an_app_printed_for_debugging_hides_its_secret() {
        let shown = format!("{:?}", kept("https://mastodon.test", "alice"));
        assert!(!shown.contains(FAKE));
        assert!(shown.contains("alice"));
        let app = App {
            service: "https://mastodon.test".into(),
            client_id: "cid".into(),
            client_secret: FAKE.into(),
            redirect_uris: vec![],
            scopes: "read write".into(),
        };
        let shown = format!("{app:?}");
        assert!(!shown.contains(FAKE) && shown.contains("cid"), "{shown}");
    }

    #[test]
    fn a_scope_is_allowed_by_itself_or_by_the_whole_it_is_part_of() {
        let mut s = kept("https://a.test", "a");
        assert!(s.allows("write:statuses") && s.allows("read"));
        s.scopes = vec!["read".into(), "write:media".into()];
        assert!(s.allows("write:media") && !s.allows("write:statuses"));
        s.scopes.clear();
        assert!(!s.allows("read:accounts"));
    }

    #[test]
    fn nothing_saved_is_no_account() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path().join("none"));
        assert_eq!(store.find("mastodon.social").unwrap(), None);
        assert_eq!(store.current().unwrap(), None);
        assert!(store.list().unwrap().is_empty());
        assert!(store.app("mastodon.social").is_none());
        assert!(!dir.path().join("none").exists(), "reading writes nothing");
    }

    // Each account has its own file; the last saved account is in use.
    #[test]
    fn each_server_has_a_file_and_the_last_saved_is_in_use() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        store
            .save(&kept("https://mastodon.social", "alice"))
            .unwrap();
        store.save(&kept("http://127.0.0.1:8080", "bob")).unwrap();
        assert!(
            dir.path()
                .join("accounts/mastodon.social_id-alice.json")
                .exists()
        );
        assert!(
            dir.path()
                .join("accounts/127.0.0.1%3A8080_id-bob.json")
                .exists()
        );
        assert_eq!(store.current().unwrap().unwrap().username, "bob");
        assert_eq!(
            store.find("MASTODON.SOCIAL").unwrap().unwrap().username,
            "alice"
        );
        store
            .save(&kept("https://mastodon.social", "carol"))
            .unwrap();
        assert_eq!(store.current().unwrap().unwrap().username, "carol");
        let hosts: Vec<String> = store
            .list()
            .unwrap()
            .iter()
            .map(|s| s.host().to_string())
            .collect();
        assert_eq!(
            hosts,
            ["127.0.0.1:8080", "mastodon.social", "mastodon.social"]
        );
    }

    // Logging the account in use out moves on to the next; logging out an
    // account that is not there says so; --all takes a broken file too.
    #[test]
    fn logging_out_removes_the_file_and_moves_on() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        store.save(&kept("https://a.test", "alice")).unwrap();
        store.save(&kept("https://b.test", "bob")).unwrap();
        assert_eq!(store.current_host().as_deref(), Some("b.test_id-bob"));
        assert!(store.remove("b.test").unwrap());
        assert!(!dir.path().join("accounts/b.test.json").exists());
        assert_eq!(store.current().unwrap().unwrap().username, "alice");
        assert_eq!(store.current_host().as_deref(), Some("a.test_id-alice"));
        assert!(!store.remove("b.test").unwrap());
        fs::write(dir.path().join("accounts/c.test.json"), "{broken").unwrap();
        let all = store.remove_all().unwrap();
        let named: Vec<(bool, &str)> = all.iter().map(|(s, h)| (s.is_some(), h.as_str())).collect();
        assert_eq!(named, [(true, "a.test"), (false, "c.test")]);
        assert!(store.list().unwrap().is_empty());
        assert_eq!(store.current().unwrap(), None);
    }

    // A broken file says where it is and how to get out of it, without
    // quoting what is in it: a token could be there.
    #[test]
    fn a_broken_file_is_an_error_that_does_not_quote_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        fs::create_dir_all(dir.path().join("accounts")).unwrap();
        fs::write(
            dir.path().join("accounts/mastodon.social.json"),
            format!("{{\"token\": \"{FAKE}\" oops"),
        )
        .unwrap();
        let e = store.find("mastodon.social").unwrap_err();
        assert_eq!(e.kind(), crate::error::Kind::Io);
        assert!(!e.to_string().contains(FAKE), "{e}");
        assert!(e.hint().unwrap().contains("mstdn logout --all"));
    }

    #[test]
    fn a_saved_account_reads_back_with_a_byte_order_mark_too() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        let a = kept("https://mastodon.social", "alice");
        store.save(&a).unwrap();
        let path = store.path_for(&kept("https://mastodon.social", "alice").key());
        let mut data = b"\xef\xbb\xbf".to_vec();
        data.extend(fs::read(&path).unwrap());
        fs::write(&path, data).unwrap();
        assert_eq!(store.find("mastodon.social").unwrap(), Some(a));
    }

    #[test]
    fn saving_leaves_no_temporary_file() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        store
            .save(&kept("https://mastodon.social", "alice"))
            .unwrap();
        let names: Vec<String> = fs::read_dir(dir.path().join("accounts"))
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names, ["mastodon.social_id-alice.json"]);
    }

    // An app is kept per server and read back; one that cannot be read is
    // registered again, and forgetting it removes its file.
    #[test]
    fn an_app_is_kept_per_server() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        let app = App {
            service: "http://127.0.0.1:9".into(),
            client_id: "cid".into(),
            client_secret: "secret".into(),
            redirect_uris: vec!["urn:ietf:wg:oauth:2.0:oob".into()],
            scopes: "read write".into(),
        };
        store.save_app(&app).unwrap();
        assert!(dir.path().join("apps/127.0.0.1_9.json").exists());
        assert_eq!(store.app("127.0.0.1:9"), Some(app));
        fs::write(dir.path().join("apps/127.0.0.1_9.json"), "{oops").unwrap();
        assert_eq!(store.app("127.0.0.1:9"), None);
        store.remove_app("127.0.0.1:9").unwrap();
        assert!(!dir.path().join("apps/127.0.0.1_9.json").exists());
    }

    #[cfg(unix)]
    #[test]
    fn the_files_are_owner_only() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        let path = store.path_for(&kept("https://mastodon.social", "alice").key());
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        // A file left with a loose mode is tightened when it is written.
        fs::write(
            &path,
            serde_json::to_vec(&kept("https://mastodon.social", "alice")).unwrap(),
        )
        .unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        store
            .save(&kept("https://mastodon.social", "alice"))
            .unwrap();
        store
            .save_app(&App {
                service: "https://mastodon.social".into(),
                client_id: "c".into(),
                client_secret: "s".into(),
                redirect_uris: vec![],
                scopes: String::new(),
            })
            .unwrap();
        for p in [
            path,
            dir.path().join(ACCOUNTS_FILE),
            dir.path().join("apps/mastodon.social.json"),
        ] {
            let mode = fs::metadata(&p).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{}", p.display());
        }
    }

    #[test]
    fn keys_a_newer_version_wrote_in_accounts_json_are_kept() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(ACCOUNTS_FILE),
            r#"{"current": "x.test", "later": [1]}"#,
        )
        .unwrap();
        let store = AccountStore::open(dir.path());
        store
            .save(&kept("https://mastodon.social", "alice"))
            .unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.path().join(ACCOUNTS_FILE)).unwrap()).unwrap();
        assert_eq!(
            v,
            serde_json::json!({"current": "mastodon.social_id-alice", "later": [1]})
        );
    }

    // The theme is kept, what a newer version wrote stays, and no file is
    // the defaults; a broken one is an error naming the file.
    #[test]
    fn the_settings_keep_the_theme_and_what_they_do_not_know() {
        let dir = tempfile::tempdir().unwrap();
        let store = AccountStore::open(dir.path());
        assert_eq!(store.settings().unwrap(), Settings::default());
        std::fs::write(dir.path().join(SETTINGS_FILE), r#"{"columns": [1]}"#).unwrap();
        let mut s = store.settings().unwrap();
        s.theme = Some("dracula".into());
        store.save_settings(&s).unwrap();
        let v: serde_json::Value =
            serde_json::from_slice(&std::fs::read(dir.path().join(SETTINGS_FILE)).unwrap())
                .unwrap();
        assert_eq!(v["theme"], "dracula");
        assert_eq!(v["columns"][0], 1);
        std::fs::write(dir.path().join(SETTINGS_FILE), "{").unwrap();
        let e = store.settings().unwrap_err();
        assert!(e.message().contains("settings.json"), "{}", e.message());
    }
}
