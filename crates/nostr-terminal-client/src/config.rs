//! User-owned configuration and signing keys; reading needs only a public key.

use crate::{
    api::{event::bytes, nip19::Identifier, nip46::Bunker},
    error::{Error, Result},
};
use k256::schnorr::{SigningKey, VerifyingKey};
use serde::Deserialize;
use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
    time::Duration,
};
use zeroize::Zeroizing;

/// The relay text search uses without an account: one that advertises
/// NIP-50 and answers it without a login.
pub(crate) const DEFAULT_SEARCH_RELAY: &str = "wss://search.nos.today";

/// Environment variable that overrides the config directory.
pub(crate) const CONFIG_DIR_ENV: &str = "NSTR_CONFIG_DIR";

/// Environment variables that describe the account in place of a saved
/// one, as `publicKey`, `relays` and `bunker` do in `config.json`. They
/// hold no secret key: posting goes through the NIP-46 signer.
pub(crate) const PUBLIC_KEY_ENV: &str = "NSTR_PUBLIC_KEY";
pub(crate) const RELAYS_ENV: &str = "NSTR_RELAYS";
pub(crate) const BUNKER_ENV: &str = "NSTR_BUNKER";

fn env_value(get: &impl Fn(&str) -> Option<String>, key: &str) -> Option<String> {
    get(key)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Whether the environment describes an account: the public key and the
/// relays, with or without a bunker.
fn env_account_set(get: impl Fn(&str) -> Option<String>) -> bool {
    [PUBLIC_KEY_ENV, RELAYS_ENV]
        .iter()
        .all(|k| env_value(&get, k).is_some())
}

/// What to say when the environment holds part of an account, such as a
/// variable another program reads: which variables are missing and which
/// are ignored. The account is then not used; the saved one is, as before
/// nstr read these variables. Only names are said: the bunker URI holds a
/// secret.
fn env_partial_warning(get: impl Fn(&str) -> Option<String>) -> Option<String> {
    let set: Vec<&str> = [PUBLIC_KEY_ENV, RELAYS_ENV, BUNKER_ENV]
        .into_iter()
        .filter(|k| env_value(&get, k).is_some())
        .collect();
    let missing: Vec<&str> = [PUBLIC_KEY_ENV, RELAYS_ENV]
        .into_iter()
        .filter(|k| env_value(&get, k).is_none())
        .collect();
    terminal_kit::cli::partial_env_warning(&set, &missing)
}

/// Say on stderr, once a run, that the environment's account is not used.
fn warn_partial_env() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    if let Some(warning) = env_partial_warning(|k| std::env::var(k).ok()) {
        ONCE.call_once(|| crate::diagnostics(&format!("warning: {warning}")));
    }
}

/// The settings the environment gives, when it gives an account. `NSTR_RELAYS`
/// is a list separated by commas or spaces.
fn env_settings(get: impl Fn(&str) -> Option<String>) -> Option<Settings> {
    let (Some(public_key), Some(relays)) =
        (env_value(&get, PUBLIC_KEY_ENV), env_value(&get, RELAYS_ENV))
    else {
        return None;
    };
    let relays: Vec<String> = relays
        .split([',', ' ', '\n', '\t'])
        .filter(|r| !r.is_empty())
        .map(str::to_string)
        .collect();
    Some(Settings {
        public_key,
        key_file: None,
        bunker: env_value(&get, BUNKER_ENV),
        relays,
        search_relays: Vec::new(),
        dm_relays: Vec::new(),
        blossom_servers: Vec::new(),
        timeout_seconds: default_timeout(),
    })
}

#[cfg(not(test))]
fn platform_config_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("nstr"))
}
// Unit tests never look at the person's own accounts.
#[cfg(test)]
fn platform_config_dir() -> Option<PathBuf> {
    // Keep the platform lookup so both builds fail the same way without one.
    dirs::config_dir()
        .map(|_| std::env::temp_dir().join(format!("nstr-test-no-config-{}", std::process::id())))
}

pub(crate) fn config_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os(CONFIG_DIR_ENV).filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(dir));
    }
    platform_config_dir().ok_or_else(|| {
        Error::file(format!(
            "cannot locate the config directory; set {CONFIG_DIR_ENV}"
        ))
    })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Settings {
    public_key: String,
    key_file: Option<PathBuf>,
    bunker: Option<String>,
    relays: Vec<String>,
    #[serde(default)]
    search_relays: Vec<String>,
    #[serde(default)]
    dm_relays: Vec<String>,
    #[serde(default)]
    blossom_servers: Vec<String>,
    #[serde(default = "default_timeout")]
    timeout_seconds: u64,
}

fn default_timeout() -> u64 {
    10
}

pub(crate) struct Config {
    pub(crate) public: String,
    pub(crate) relays: Vec<String>,
    pub(crate) timeout: Duration,
    pub(crate) search_relays: Vec<String>,
    pub(crate) dm_relays: Vec<String>,
    pub(crate) blossom_servers: Vec<String>,
    key_file: Option<PathBuf>,
    pub(crate) bunker: Option<Bunker>,
}

impl Config {
    #[cfg(test)]
    pub(crate) fn load() -> Result<Self> {
        Self::load_account(None)
    }

    pub(crate) fn load_account(account: Option<&str>) -> Result<Self> {
        if account.is_none()
            && let Some(config) = Self::from_env()?
        {
            return Ok(config);
        }
        let path = crate::accounts::path(account)?;
        let file = File::open(&path).map_err(|e| {
            let mut error = Error::file(format!("cannot open config {}: {e}", path.display()));
            if e.kind() == std::io::ErrorKind::NotFound && account.is_none() {
                error.hint = Some(
                    if crate::accounts::list().is_ok_and(|names| !names.is_empty()) {
                        "choose an account with `nstr accounts --use NAME`"
                    } else {
                        "no account is saved; run `nstr login` first"
                    }
                    .into(),
                );
            }
            error
        })?;
        let settings: Settings = serde_json::from_reader(file.take(65537))
            .map_err(|e| Error::file(format!("cannot parse config: {e}")))?;
        Self::from_settings(settings, path.parent().unwrap_or(Path::new(".")))
    }

    /// The account the environment describes, for a job with no one at the
    /// keyboard: `NSTR_PUBLIC_KEY` and `NSTR_RELAYS`, and `NSTR_BUNKER` to
    /// post through a NIP-46 signer. None unless both of the first two are
    /// set.
    fn from_env() -> Result<Option<Self>> {
        warn_partial_env();
        env_settings(|k| std::env::var(k).ok())
            .map(|settings| {
                // The same checks as for config.json, with a usage status:
                // the value to fix is in the environment, not in a file.
                Self::from_settings(settings, Path::new(".")).map_err(|mut e| {
                    e.status = terminal_kit::error::Kind::Usage.exit_code();
                    e.hint = Some(format!(
                        "check {PUBLIC_KEY_ENV}, {RELAYS_ENV} and {BUNKER_ENV}"
                    ));
                    e
                })
            })
            .transpose()
    }

    /// Check what a config file or the environment says. A relative key
    /// path is read beside `base`.
    fn from_settings(settings: Settings, base: &Path) -> Result<Self> {
        let key = if settings.public_key.len() == 64 {
            bytes::<32>(&settings.public_key)
        } else {
            match Identifier::decode(&settings.public_key) {
                Ok(Identifier::Public(k) | Identifier::Profile { public: k, .. }) => Ok(k),
                _ => Err(Error::file("publicKey must be hex, npub or nprofile")),
            }
        }
        .map_err(|_invalid| Error::file("publicKey must be hex, npub or nprofile"))?;
        VerifyingKey::from_slice(&key)
            .map_err(|_invalid| Error::file("publicKey is not a secp256k1 public key"))?;
        if settings.key_file.is_some() && settings.bunker.is_some() {
            return Err(Error::file(terminal_kit::n!(
                "keyFile and bunker cannot be configured together"
            )));
        }
        if !(1..=300).contains(&settings.timeout_seconds) {
            return Err(Error::file("timeoutSeconds must be between 1 and 300"));
        }
        let relays = relay_urls(settings.relays)?;
        let bunker = settings.bunker.map(|uri| Bunker::parse(&uri)).transpose()?;
        let key_file = settings
            .key_file
            .map(|p| if p.is_absolute() { p } else { base.join(p) });
        Ok(Self {
            public: hex::encode(key),
            relays,
            timeout: Duration::from_secs(settings.timeout_seconds),
            search_relays: optional_relays(settings.search_relays)?,
            dm_relays: optional_relays(settings.dm_relays)?,
            blossom_servers: settings
                .blossom_servers
                .into_iter()
                .map(|s| crate::api::media::server_url(&s))
                .collect::<Result<_>>()?,
            key_file,
            bunker,
        })
    }

    /// Public reads have no identity or signer when no account is saved.
    pub(crate) fn load_read(account: Option<&str>, relays: &[String]) -> Result<Self> {
        if account.is_none() {
            warn_partial_env();
        }
        let mut config = if account.is_none()
            && !env_account_set(|k| std::env::var(k).ok())
            && crate::accounts::current()?.is_none()
            && crate::accounts::list()?.is_empty()
        {
            let relays = relay_urls(vec!["wss://relay.damus.io".into(), "wss://nos.lol".into()])?;
            Self {
                public: String::new(),
                // Neither relay above offers text search (NIP-50), so text
                // search without an account goes to one that does.
                search_relays: relay_urls(vec![DEFAULT_SEARCH_RELAY.into()])?,
                relays,
                timeout: Duration::from_secs(default_timeout()),
                dm_relays: vec![],
                blossom_servers: vec![],
                key_file: None,
                bunker: None,
            }
        } else {
            Self::load_account(account)?
        };
        if !relays.is_empty() {
            config.relays = read_relays(relays.to_vec())?;
            config.search_relays.clone_from(&config.relays);
        }
        Ok(config)
    }

    pub(crate) fn signing_key(&self) -> Result<SigningKey> {
        let path = self
            .key_file
            .as_ref()
            .ok_or_else(|| Error::usage("posting requires keyFile or bunker in the config"))?;
        let key = read_signing_key(path)?;
        if hex::encode(key.verifying_key().to_bytes()) != self.public {
            return Err(Error::file(terminal_kit::n!(
                "key file does not match publicKey"
            )));
        }
        Ok(key)
    }
}

/// Read a user-owned key file. Login and signing share these checks.
pub(crate) fn read_signing_key(path: &Path) -> Result<SigningKey> {
    let meta = std::fs::symlink_metadata(path).map_err(|_invalid| {
        Error::file(terminal_kit::n!(
            "Cannot inspect key file; check that it exists and is readable."
        ))
    })?;
    if !meta.file_type().is_file() {
        return Err(Error::file(terminal_kit::n!(
            "keyFile must be a regular file, not a symlink"
        )));
    }
    let file = File::open(path).map_err(|_invalid| {
        Error::file(terminal_kit::n!(
            "Cannot open key file; check its permissions."
        ))
    })?;
    let meta = file.metadata().map_err(Error::file)?;
    if !meta.is_file() || meta.len() > 1024 {
        return Err(Error::file(terminal_kit::n!(
            "key file must be a regular file of at most 1024 bytes"
        )));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if meta.permissions().mode() & 0o777 != 0o600 {
            return Err(Error::file(terminal_kit::n!(
                "key file must be accessible only to its owner; nstr login fixes it"
            )));
        }
    }
    let mut content = Zeroizing::new(String::new());
    file.take(1025)
        .read_to_string(&mut content)
        .map_err(|_invalid| Error::file(terminal_kit::n!("cannot read key file as UTF-8")))?;
    if content.len() > 1024 {
        return Err(Error::file(terminal_kit::n!("key file exceeds 1024 bytes")));
    }
    let raw = Zeroizing::new(if content.trim().len() == 64 {
        let normalized = Zeroizing::new(content.trim().to_ascii_lowercase());
        bytes::<32>(&normalized).map_err(|_invalid| {
            Error::file(terminal_kit::n!(
                "key file must contain one hex or nsec secret key"
            ))
        })?
    } else {
        match Identifier::decode(content.trim()) {
            Ok(Identifier::Secret(k)) => k,
            _ => {
                return Err(Error::file(terminal_kit::n!(
                    "key file must contain one hex or nsec secret key"
                )));
            }
        }
    });
    let key = SigningKey::from_slice(raw.as_ref()).map_err(|_invalid| {
        Error::file(terminal_kit::n!(
            "key file contains an invalid secret scalar"
        ))
    })?;
    Ok(key)
}

/// Normalize user-configured relay addresses without reflecting credentials in errors.
pub(crate) fn relay_urls(values: Vec<String>) -> Result<Vec<String>> {
    if values.is_empty() || values.len() > 16 {
        return Err(Error::file(terminal_kit::n!(
            "configure between 1 and 16 relays"
        )));
    }
    let mut relays = Vec::new();
    for value in values {
        let url = url::Url::parse(&value).map_err(|_invalid| {
            Error::file(terminal_kit::n!("each relay must be a ws:// or wss:// URL"))
        })?;
        if !matches!(url.scheme(), "ws" | "wss")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.fragment().is_some()
            || value.chars().any(char::is_whitespace)
        {
            return Err(Error::file(terminal_kit::n!(
                "relay URLs require ws:// or wss://, a host, no credentials and no fragment"
            )));
        }
        let normalized = url.to_string();
        if !relays.contains(&normalized) {
            relays.push(normalized);
        }
    }
    Ok(relays)
}

fn optional_relays(values: Vec<String>) -> Result<Vec<String>> {
    if values.is_empty() {
        Ok(values)
    } else {
        relay_urls(values)
    }
}

#[cfg(test)]
impl Config {
    pub(crate) fn test_key(key: &SigningKey, dir: &Path) -> Self {
        let path = dir.join("key");
        std::fs::write(&path, hex::encode(key.to_bytes())).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        Self {
            public: hex::encode(key.verifying_key().to_bytes()),
            relays: vec!["ws://127.0.0.1:1/".into()],
            search_relays: vec![],
            dm_relays: vec![],
            blossom_servers: vec![],
            timeout: Duration::from_secs(1),
            key_file: Some(path),
            bunker: None,
        }
    }
}

/// Command overrides require TLS except on loopback development relays.
pub(crate) fn read_relays(values: Vec<String>) -> Result<Vec<String>> {
    let relays = relay_urls(values)?;
    for relay in &relays {
        let url = url::Url::parse(relay).map_err(Error::usage)?;
        let local = match url.host() {
            Some(url::Host::Domain(host)) => host.eq_ignore_ascii_case("localhost"),
            Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
            Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
            None => false,
        };
        if url.scheme() == "ws" && !local {
            return Err(Error::usage(
                "relay URLs require wss:// except for ws:// on localhost",
            ));
        }
    }
    Ok(relays)
}

#[cfg(test)]
mod anonymous_tests {
    use super::*;

    const ALICE: &str = "76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742";

    fn vars<'a>(set: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        |k| {
            set.iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn the_environment_describes_an_account_without_a_key_file() {
        assert!(env_settings(vars(&[])).is_none());
        assert!(env_settings(vars(&[(BUNKER_ENV, " ")])).is_none());
        let bunker = format!("bunker://{ALICE}?relay=ws%3A%2F%2F127.0.0.1%3A7000&secret=s3cret");
        let settings = env_settings(vars(&[
            (PUBLIC_KEY_ENV, ALICE),
            (RELAYS_ENV, "ws://127.0.0.1:7001, ws://127.0.0.1:7002\n"),
            (BUNKER_ENV, &bunker),
        ]))
        .unwrap();
        let config = Config::from_settings(settings, Path::new(".")).unwrap();
        assert_eq!(config.public, ALICE);
        assert_eq!(
            config.relays,
            ["ws://127.0.0.1:7001/", "ws://127.0.0.1:7002/"]
        );
        assert!(config.bunker.is_some());
        assert!(config.key_file.is_none());
        // Reading needs no signer.
        let read = env_settings(vars(&[
            (PUBLIC_KEY_ENV, ALICE),
            (RELAYS_ENV, "wss://relay.example"),
        ]))
        .unwrap();
        assert!(
            Config::from_settings(read, Path::new("."))
                .unwrap()
                .bunker
                .is_none()
        );
    }

    // Part of the account, set for another program, stopped every command
    // that runs on the saved account with a usage error.
    #[test]
    fn part_of_the_account_in_the_environment_is_left_unused_with_a_warning() {
        let bunker = format!("bunker://{ALICE}?relay=wss%3A%2F%2Fsigner.example&secret=s3cret");
        for (set, warning) in [
            (
                vec![(BUNKER_ENV, bunker.as_str())],
                "NSTR_PUBLIC_KEY and NSTR_RELAYS are not set, so NSTR_BUNKER is ignored",
            ),
            (
                vec![(BUNKER_ENV, bunker.as_str()), (PUBLIC_KEY_ENV, ALICE)],
                "NSTR_RELAYS is not set, so NSTR_PUBLIC_KEY and NSTR_BUNKER are ignored",
            ),
            (
                vec![(RELAYS_ENV, "wss://relay.example 🐈‍⬛")],
                "NSTR_PUBLIC_KEY is not set, so NSTR_RELAYS is ignored",
            ),
            (
                vec![(PUBLIC_KEY_ENV, ALICE), (RELAYS_ENV, " \n")],
                "NSTR_RELAYS is not set, so NSTR_PUBLIC_KEY is ignored",
            ),
        ] {
            assert!(env_settings(vars(&set)).is_none(), "{set:?}");
            assert!(!env_account_set(vars(&set)), "{set:?}");
            assert_eq!(env_partial_warning(vars(&set)).as_deref(), Some(warning));
        }
        for set in [
            vec![],
            vec![(BUNKER_ENV, " ")],
            vec![(PUBLIC_KEY_ENV, ALICE), (RELAYS_ENV, "wss://relay.example")],
            vec![
                (PUBLIC_KEY_ENV, ALICE),
                (RELAYS_ENV, "wss://relay.example"),
                (BUNKER_ENV, bunker.as_str()),
            ],
        ] {
            assert_eq!(env_partial_warning(vars(&set)), None, "{set:?}");
        }
    }

    #[test]
    fn read_relay_validation_bounds_and_local_plaintext() {
        for url in [
            "wss://relay.example",
            "ws://localhost:8080",
            "ws://127.0.0.1:9000",
            "ws://[::1]:9000",
        ] {
            assert!(read_relays(vec![url.into()]).is_ok(), "{url}");
        }
        for url in [
            "ws://relay.example",
            "https://relay.example",
            "wss://user:pass@relay.example",
            "wss://relay.example/#fragment",
            "wss://",
        ] {
            assert!(read_relays(vec![url.into()]).is_err(), "{url}");
        }
        assert!(read_relays(vec![]).is_err());
        assert!(read_relays(vec!["wss://relay.example".into(); 16]).is_ok());
        assert!(read_relays(vec!["wss://relay.example".into(); 17]).is_err());
    }

    #[test]
    fn no_account_uses_default_relays_without_connecting() {
        let config = Config::load_read(None, &[]).unwrap();
        assert_eq!(config.relays, ["wss://relay.damus.io/", "wss://nos.lol/"]);
        // Neither default relay offers text search (NIP-50); one that does
        // serves it, so `nstr search TEXT` works without an account.
        assert_eq!(config.search_relays, ["wss://search.nos.today/"]);
        assert!(config.public.is_empty());
        assert!(config.key_file.is_none());
        assert!(config.bunker.is_none());
    }
}
