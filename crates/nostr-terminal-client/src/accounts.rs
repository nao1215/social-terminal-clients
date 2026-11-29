//! Named configuration files; secrets stay in the referenced key file or bunker.
use crate::{
    config::config_dir,
    error::{Error, Result},
};
use std::path::PathBuf;

pub(crate) fn name(value: &str) -> Result<&str> {
    if value.is_empty()
        || value.len() > 64
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(Error::usage(terminal_kit::n!(
            "account names use 1–64 ASCII letters, digits, - or _"
        )));
    }
    Ok(value)
}
pub(crate) fn path(account: Option<&str>) -> Result<PathBuf> {
    let dir = config_dir()?;
    let selected = if account.is_none() {
        match std::fs::read_to_string(dir.join("active-account")) {
            Ok(s) => Some(s),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => return Err(Error::file(e)),
        }
    } else {
        None
    };
    match account.or(selected.as_deref()) {
        Some("default") => Ok(dir.join("config.json")),
        Some(a) => Ok(dir.join("accounts").join(format!("{}.json", name(a)?))),
        None => Ok(dir.join("config.json")),
    }
}
pub(crate) fn list() -> Result<Vec<String>> {
    let root = config_dir()?;
    let mut names = if root.join("config.json").exists() {
        vec!["default".into()]
    } else {
        Vec::new()
    };
    let dir = root.join("accounts");
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(names),
        Err(e) => return Err(Error::file(e)),
    };
    for entry in entries {
        let p = entry.map_err(Error::file)?.path();
        if p.extension().is_some_and(|s| s == "json")
            && let Some(s) = p.file_stem().and_then(|s| s.to_str())
        {
            names.push(name(s)?.to_owned());
        }
    }
    names.sort();
    Ok(names)
}
pub(crate) const TAKEN: &str = terminal_kit::n!(
    "An account with this name is already saved. Choose another name, such as work."
);

/// Whether an account by this name is saved.
pub(crate) fn exists(account: &str) -> Result<bool> {
    Ok(path(Some(name(account)?))?.exists())
}

/// `main`, or `main-2` and so on when that is saved, for a login form's default.
pub(crate) fn unused_name() -> String {
    (1..100)
        .map(|n| {
            if n == 1 {
                "main".to_owned()
            } else {
                format!("main-{n}")
            }
        })
        .find(|name| !exists(name).unwrap_or(false))
        .unwrap_or_else(|| "main".into())
}

/// The account used without `--account`: the selected one, or `default`
/// when only the original config.json exists. `None` when nothing is saved.
pub(crate) fn current() -> Result<Option<String>> {
    let dir = config_dir()?;
    match std::fs::read_to_string(dir.join("active-account")) {
        Ok(s) => return Ok(Some(s.trim().to_owned())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(Error::file(e)),
    }
    Ok(dir
        .join("config.json")
        .exists()
        .then(|| "default".to_owned()))
}
pub(crate) fn select(account: &str) -> Result<()> {
    crate::config::Config::load_account(Some(account))?;
    std::fs::write(config_dir()?.join("active-account"), name(account)?).map_err(Error::file)
}

/// Save only a new configuration, validating it locally before keeping it.
pub(crate) fn add(account: Option<&str>, value: serde_json::Value) -> Result<()> {
    use std::io::Write;
    if !value.is_object() {
        return Err(Error::usage("account configuration must be a JSON object"));
    }
    let path = path(account)?;
    std::fs::create_dir_all(
        path.parent()
            .ok_or_else(|| Error::file("account directory missing"))?,
    )
    .map_err(Error::file)?;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            Error::usage(TAKEN)
        } else {
            Error::file(e)
        }
    })?;
    let result = file
        .write_all(value.to_string().as_bytes())
        .map_err(Error::file)
        .and_then(|()| crate::config::Config::load_account(account).map(|_| ()));
    if result.is_err() {
        drop(file);
        std::fs::remove_file(path).map_err(Error::file)?;
    }
    result
}

pub(crate) fn remove(account: &str) -> Result<()> {
    std::fs::remove_file(path(Some(account))?).map_err(Error::file)?;
    let active = config_dir()?.join("active-account");
    match std::fs::read_to_string(&active) {
        Ok(s) if s == account => std::fs::remove_file(active).map_err(Error::file),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(Error::file(e)),
    }
}
