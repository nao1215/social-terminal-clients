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
        let key_file = settings.key_file.map(|p| {
            if p.is_absolute() {
                p
            } else {
                path.parent().unwrap_or(Path::new(".")).join(p)
            }
        });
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
        let mut config = if account.is_none()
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
