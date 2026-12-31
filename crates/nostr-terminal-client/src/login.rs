//! Local login validation shared by the command and full-screen form.
use crate::{
    accounts,
    api::{actions, nip46::Bunker},
    config::{read_signing_key, relay_urls},
    error::{Error, Result},
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, Write},
    path::{Path, PathBuf},
};
use terminal_kit::i18n::Lang;
use terminal_kit::n;

pub(crate) struct Details {
    pub name: Option<String>,
    pub public: Option<String>,
    pub key_file: Option<PathBuf>,
    pub bunker: Option<String>,
    pub relays: Vec<String>,
    /// Empty input uses the reading relays, matching anonymous reading.
    pub search_relays: Vec<String>,
    /// The language prompts and messages are written in.
    pub lang: Lang,
    pub repaired: Option<PathBuf>,
}

pub(crate) const SAVE_KEY: &str = n!("Save the secret key in a file, then enter its path.");
pub(crate) const INTRO: &str = n!(
    "Your account is a key pair. If you already use Nostr, export its secret key (nsec) from your app; if not, create an account in a Nostr app first. Save the nsec as one line in a file on this computer.\nnstr reads that file only to sign and decrypt. It never sends the secret key.\nOr use a NIP-46 bunker (remote signer), or leave the key file empty and enter your npub to read only.\nRelays are servers that send and receive your notes. Copy them from your Nostr app's relay settings, or start with wss://relay.damus.io."
);

pub(crate) const READ_ONLY: &str =
    n!("Read only: enter your public key (npub). Posting needs a key file or a bunker.");
const BUNKER_PUBLIC: &str =
    n!("Enter your account's public key, the npub shown on your profile, not the bunker's key.");
pub(crate) const NEED_SOURCE: &str = n!("Enter a key file path or a NIP-46 bunker URI.");

/// Catch pasted secrets before treating them as paths or including them in errors.
pub(crate) fn refuse_secret(value: &str) -> Result<()> {
    let value = value.trim();
    if value.to_ascii_lowercase().starts_with("nsec")
        || (value.len() == 64 && value.bytes().all(|b| b.is_ascii_hexdigit()))
    {
        return Err(Error::usage(SAVE_KEY));
    }
    Ok(())
}

/// Repair permissions through an open descriptor, never through a symlink.
#[cfg_attr(
    unix,
    expect(
        unsafe_code,
        reason = "the owner of the key file is compared with geteuid(2)"
    )
)]
fn make_private(path: &Path) -> Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
        let meta = std::fs::symlink_metadata(path).map_err(|_invalid| {
            Error::file(n!(
                "Cannot inspect key file; check that it exists and is readable."
            ))
        })?;
        if !meta.is_file() {
            return Err(Error::file(n!(
                "keyFile must be a regular file, not a symlink"
            )));
        }
        let file = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(path)
            .map_err(|_invalid| Error::file(n!("Cannot open key file; check its permissions.")))?;
        let meta = file.metadata().map_err(Error::file)?;
        if !meta.is_file() {
            return Err(Error::file(n!(
                "keyFile must be a regular file, not a symlink"
            )));
        }
        // SAFETY: geteuid has no arguments or memory preconditions.
        if meta.uid() != unsafe { libc::geteuid() } {
            return Err(Error::file(n!("The key file must belong to you.")));
        }
        if meta.permissions().mode() & 0o777 != 0o600 {
            file.set_permissions(std::fs::Permissions::from_mode(0o600))
                .map_err(|_error| Error::file(n!("Cannot make the key file private (600). Check its ownership and filesystem permissions.")))?;
            return Ok(true);
        }
    }
    #[cfg(not(unix))]
    let _ = path;
    Ok(false)
}

pub(crate) fn private_message(lang: Lang, path: &Path) -> String {
    crate::i18n::CATALOG.tf(
        lang,
        n!("Made {} readable by you only (600)."),
        &[&home_relative(path)],
    )
}

/// `path` with the home folder written as `~`, as people type it.
pub(crate) fn home_relative(path: &Path) -> String {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    match home
        .as_deref()
        .and_then(|home| path.strip_prefix(home).ok())
    {
        Some(rest) if !rest.as_os_str().is_empty() => {
            format!("~{}{}", std::path::MAIN_SEPARATOR, rest.display())
        }
        _ => path.display().to_string(),
    }
}

pub(crate) fn file_public(path: &Path) -> Result<String> {
    refuse_secret(&path.to_string_lossy())?;
    let key = read_signing_key(path)?;
    Ok(hex::encode(key.verifying_key().to_bytes()))
}

pub(crate) fn public(value: &str) -> Result<String> {
    let invalid = || Error::usage(n!("Enter a valid public key as hex, npub or nprofile."));
    let value = value.trim();
    let hex = value.to_ascii_lowercase();
    let normalized = actions::public(if value.len() == 64 { &hex } else { value })
        .map_err(|_invalid| invalid())?
        .to_ascii_lowercase();
    let bytes = crate::api::event::bytes::<32>(&normalized).map_err(|_invalid| invalid())?;
    k256::schnorr::VerifyingKey::from_slice(&bytes).map_err(|_invalid| invalid())?;
    Ok(normalized)
}

pub(crate) fn relays(value: &str) -> Vec<String> {
    value
        .split([',', '\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

impl Default for Details {
    fn default() -> Self {
        Self {
            name: None,
            public: None,
            key_file: None,
            bunker: None,
            relays: Vec::new(),
            search_relays: Vec::new(),
            lang: Lang::En,
            repaired: None,
        }
    }
}

impl Details {
    pub(crate) fn source(&mut self, value: &str) -> Result<()> {
        let value = value.trim();
        refuse_secret(value)?;
        if value.is_empty() {
            return Err(Error::usage(NEED_SOURCE));
        }
        if value.starts_with("bunker://") {
            Bunker::parse(value)?;
            self.bunker = Some(value.into());
            self.key_file = None;
        } else {
            let path = terminal_kit::files::expand_home(value);
            if make_private(&path)? {
                self.repaired = Some(path.clone());
            }
            self.public = Some(file_public(&path)?);
            self.key_file = Some(path);
            self.bunker = None;
        }
        Ok(())
    }

    pub(crate) fn validate(&self) -> Result<(String, Value)> {
        let name = accounts::name(self.name.as_deref().unwrap_or(""))?;
        if self.key_file.is_some() && self.bunker.is_some() {
            return Err(Error::usage(n!(
                "keyFile and bunker cannot be configured together"
            )));
        }
        let supplied = self.public.as_deref().map(public).transpose()?;
        let (public, path) = if let Some(path) = &self.key_file {
            // Inspect the original path first, so canonicalize cannot hide a symlink.
            let derived = file_public(path)?;
            if supplied.as_ref().is_some_and(|p| p != &derived) {
                return Err(Error::file(n!("key file does not match publicKey")));
            }
            let absolute = std::fs::canonicalize(path)
                .map_err(|_invalid| Error::file(n!("Cannot resolve the key file path.")))?;
            (derived, Some(absolute))
        } else {
            (
                supplied.ok_or_else(|| {
                    Error::usage(n!(
                        "Public key is required for a bunker or read-only account."
                    ))
                })?,
                None,
            )
        };
        if let Some(uri) = &self.bunker {
            Bunker::parse(uri)?;
        }
        let relays = relay_urls(self.relays.clone())?;
        let search_relays = self.search_urls()?;
        Ok((
            name.into(),
            json!({"publicKey":public,"keyFile":path,"bunker":self.bunker,"relays":relays,"searchRelays":search_relays}),
        ))
    }

    fn search_urls(&self) -> Result<Vec<String>> {
        relay_urls(if self.search_relays.is_empty() {
            self.relays.clone()
        } else {
            self.search_relays.clone()
        })
    }

    /// Missing values are prompted only for a terminal; redirected stdin is never read.
    pub(crate) fn complete(
        &mut self,
        reader: &mut impl BufRead,
        writer: &mut impl Write,
        terminal: bool,
    ) -> Result<()> {
        if let Some(path) = &self.key_file {
            refuse_secret(&path.to_string_lossy())?;
            if make_private(path)? {
                message(writer, self.lang, &private_message(self.lang, path))?;
            }
        }
        if !terminal {
            if self.name.is_none()
                || (self.public.is_none() && self.key_file.is_none())
                || self.relays.is_empty()
            {
                return Err(Error::usage(n!(
                    "login requires NAME, --public-key (or --key-file), and --relay without a terminal"
                )));
            }
            return Ok(());
        }
        message(writer, self.lang, INTRO)?;
        self.prompt(reader, writer, true)
    }

    // `raw` is false in tests; only the source prompt disables echo on the real terminal.
    fn prompt(
        &mut self,
        reader: &mut impl BufRead,
        writer: &mut impl Write,
        raw: bool,
    ) -> Result<()> {
        if self.name.is_none() {
            loop {
                let default = accounts::unused_name();
                let prompt =
                    crate::i18n::CATALOG.tf(self.lang, n!("Account name [{}]: "), &[&default]);
                let name = ask(reader, writer, self.lang, &prompt, false)?;
                let name = if name.is_empty() { default } else { name };
                match accounts::name(&name).and_then(accounts::exists) {
                    Ok(true) => message(writer, self.lang, accounts::TAKEN)?,
                    Ok(false) => {
                        self.name = Some(name);
                        break;
                    }
                    Err(e) => message(writer, self.lang, &e.error)?,
                }
            }
        }
        if self.key_file.is_none() && self.bunker.is_none() {
            loop {
                let source = ask(
                    reader,
                    writer,
                    self.lang,
                    n!("Key file path or bunker URI (not shown as you type): "),
                    raw,
                )?;
                if source.is_empty() {
                    message(writer, self.lang, READ_ONLY)?;
                    break;
                }
                let supplied = self.public.clone();
                let result = self.source(&source);
                if let Some(path) = self.repaired.take() {
                    message(writer, self.lang, &private_message(self.lang, &path))?;
                }
                match result {
                    Ok(()) => {
                        if supplied.is_some() {
                            self.public = supplied;
                        }
                        // The input was not shown, so say what it was taken to be.
                        if let (Some(path), Some(public)) = (&self.key_file, &self.public) {
                            let npub = crate::output::user(public)?["username"]
                                .as_str()
                                .unwrap_or_default()
                                .to_owned();
                            message(
                                writer,
                                self.lang,
                                &format!(
                                    "{} {} ({npub})",
                                    label(self.lang, n!("Key file:")),
                                    path.display()
                                ),
                            )?;
                        } else if self.bunker.is_some() {
                            message(writer, self.lang, n!("Signing with the NIP-46 bunker."))?;
                        }
                        break;
                    }
                    // A secret was refused before this, so the input can be shown.
                    Err(e)
                        if crate::login::refuse_secret(&source).is_ok() && !source.is_empty() =>
                    {
                        message(
                            writer,
                            self.lang,
                            &format!("{source}: {}", label(self.lang, &e.error)),
                        )?;
                    }
                    Err(e) => message(writer, self.lang, &e.error)?,
                }
            }
        }
        if let Some(path) = &self.key_file {
            let derived = file_public(path)?;
            if let Some(supplied) = &self.public
                && public(supplied)? != derived
            {
                return Err(Error::file(n!("key file does not match publicKey")));
            }
            self.public = Some(derived);
        } else if self.public.is_none() {
            if self.bunker.is_some() {
                message(writer, self.lang, BUNKER_PUBLIC)?;
            }
            loop {
                let value = ask(
                    reader,
                    writer,
                    self.lang,
                    n!("Public key (hex, npub or nprofile): "),
                    false,
                )?;
                match public(&value) {
                    Ok(public) => {
                        self.public = Some(public);
                        break;
                    }
                    Err(e) => message(writer, self.lang, &e.error)?,
                }
            }
        }
        if self.relays.is_empty() {
            message(
                writer,
                self.lang,
                n!(
                    "Enter 1 to 16 relays, one per line or comma separated; an empty line finishes."
                ),
            )?;
            loop {
                let line = ask(reader, writer, self.lang, n!("Relay URL: "), false)?;
                if line.is_empty() {
                    match relay_urls(self.relays.clone()) {
                        Ok(values) => {
                            self.relays = values;
                            break;
                        }
                        Err(e) => message(writer, self.lang, &e.error)?,
                    }
                } else {
                    let mut next = self.relays.clone();
                    next.extend(relays(&line));
                    match relay_urls(next) {
                        Ok(values) => self.relays = values,
                        Err(e) => message(writer, self.lang, &e.error)?,
                    }
                }
            }
        }
        if self.search_relays.is_empty() {
            loop {
                let prompt = crate::i18n::CATALOG.tf(
                    self.lang,
                    n!("Search relays (optional, comma separated; empty uses {}): "),
                    &[&self.relays.join(", ")],
                );
                let value = ask(reader, writer, self.lang, &prompt, false)?;
                self.search_relays = relays(&value);
                match self.search_urls() {
                    Ok(_) => break,
                    Err(e) => message(writer, self.lang, &e.error)?,
                }
            }
        }
        Ok(())
    }
}

/// Tell an interactive login what was saved and what to run next.
pub(crate) fn saved(writer: &mut impl Write, lang: Lang, name: &str) -> Result<()> {
    let text = label(
        lang,
        n!("Saved the account {} and switched to it. Run nstr to open it."),
    )
    .replacen("{}", name, 1);
    message(writer, lang, &text)
}

/// CLI help in the current locale. Prompts keep their explicit language.
pub(crate) fn localized(value: &str) -> &str {
    label(locale_lang(), value)
}

/// `value` in the user's language, for text put together around it.
fn label(lang: Lang, value: &str) -> &str {
    crate::i18n::CATALOG.t(lang, value)
}

/// The language of the user's locale, English when it names none nstr speaks.
pub(crate) fn locale_lang() -> Lang {
    Lang::from_code(terminal_kit::locale::language_from_locale(|key| {
        std::env::var(key).ok()
    }))
    .unwrap_or(Lang::En)
}

fn message(writer: &mut impl Write, lang: Lang, value: &str) -> Result<()> {
    writeln!(writer, "{}", crate::i18n::CATALOG.t(lang, value)).map_err(Error::file)
}

struct RawInput;
impl Drop for RawInput {
    fn drop(&mut self) {
        if let Err(error) = crossterm::terminal::disable_raw_mode() {
            crate::diagnostics(&crate::i18n::CATALOG.tf(
                locale_lang(),
                n!("Cannot restore terminal: {}"),
                &[&error.to_string()],
            ));
        }
    }
}

thread_local! {
    static ENDED_WITH_CR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn ask(
    reader: &mut impl BufRead,
    writer: &mut impl Write,
    lang: Lang,
    label: &str,
    hidden: bool,
) -> Result<String> {
    // Disable echo before displaying the prompt: even a pasted secret is never echoed.
    let guard = if hidden {
        crossterm::terminal::enable_raw_mode().map_err(Error::file)?;
        Some(RawInput)
    } else {
        None
    };
    write!(writer, "{}", crate::i18n::CATALOG.t(lang, label)).map_err(Error::file)?;
    writer.flush().map_err(Error::file)?;
    let mut value = zeroize::Zeroizing::new(Vec::new());
    let mut first = true;
    loop {
        let mut byte = [0];
        if reader.read(&mut byte).map_err(Error::file)? == 0 {
            return Err(Error::usage(n!("Login cancelled: end of input.")));
        }
        // A CRLF answer leaves its LF for the next prompt (Windows consoles send
        // both). Taking that LF as an empty answer would skip the hidden key
        // prompt, and the next paste would be echoed by a visible prompt.
        let after_cr = std::mem::replace(&mut first, false) && ENDED_WITH_CR.get();
        ENDED_WITH_CR.set(false);
        match byte[0] {
            b'\n' if after_cr => continue,
            b'\r' => {
                ENDED_WITH_CR.set(true);
                break;
            }
            b'\n' => break,
            3 | 4 => return Err(Error::usage(n!("Login cancelled."))),
            8 | 127 => while value.pop().is_some_and(|b| b & 0xc0 == 0x80) {},
            21 => value.clear(),
            b => value.push(b),
        }
        if value.len() > 8192 {
            return Err(Error::usage(n!("Login input is too long.")));
        }
    }
    if hidden {
        write!(writer, "\r\n").map_err(Error::file)?;
    }
    drop(guard);
    String::from_utf8(value.to_vec())
        .map(|s| s.trim().to_owned())
        .map_err(|_invalid| Error::usage(n!("Login input must be UTF-8.")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::nip19::Identifier;
    use std::io::Cursor;

    #[test]
    fn contract_login_defaults_search_to_reading_relays() {
        let details = Details {
            name: Some("reader".into()),
            public: Some("76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742".into()),
            relays: vec!["ws://127.0.0.1:1234".into()],
            ..Details::default()
        };
        let (_, value) = details.validate().unwrap();
        assert_eq!(value["searchRelays"], value["relays"]);
    }

    #[test]
    fn contract_prompt_saves_validated_search_relays() {
        let mut details = Details {
            name: Some("reader".into()),
            public: Some("76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742".into()),
            relays: vec!["ws://127.0.0.1:1234".into()],
            ..Details::default()
        };
        let output = run_prompt(&mut details, "\nhttps://invalid\nws://127.0.0.1:5678\n");
        assert!(output.contains("Search relays"), "{output}");
        assert_eq!(
            details.validate().unwrap().1["searchRelays"],
            json!(["ws://127.0.0.1:5678/"])
        );
    }

    fn fixture() -> (tempfile::TempDir, PathBuf, String, String) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("key");
        let secret = "01".repeat(32);
        std::fs::write(&path, &secret).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        let public = file_public(&path).unwrap();
        (dir, path, secret, public)
    }
    fn run_prompt(details: &mut Details, input: &str) -> String {
        let mut output = Vec::new();
        details
            .prompt(&mut Cursor::new(input), &mut output, false)
            .unwrap();
        String::from_utf8(output).unwrap()
    }

    #[cfg(unix)]
    #[test]
    fn login_repairs_permissions_reports_once_in_both_languages_and_refuses_links() {
        use std::os::unix::fs::{PermissionsExt, symlink};
        for lang in [Lang::En, Lang::Ja] {
            let (dir, path, _secret, _) = fixture();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let mut details = Details {
                lang,
                ..Details::default()
            };
            let output = run_prompt(
                &mut details,
                &format!("\n{}\nws://127.0.0.1:1\n\n\n", path.display()),
            );
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o600
            );
            assert_eq!(output.matches(&private_message(lang, &path)).count(), 1);
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let mut output = Vec::new();
            details
                .complete(&mut Cursor::new(""), &mut output, false)
                .unwrap();
            assert!(
                String::from_utf8(output)
                    .unwrap()
                    .contains(&private_message(lang, &path))
            );
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
            let link = dir.path().join("link");
            symlink(&path, &link).unwrap();
            assert!(
                details
                    .source(link.to_str().unwrap())
                    .unwrap_err()
                    .error
                    .contains("symlink")
            );
            assert_eq!(
                std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
                0o644
            );
        }
    }

    #[test]
    fn japanese_prompt_translates_validation_errors() {
        let (_dir, path, _secret, _) = fixture();
        let mut details = Details {
            lang: Lang::Ja,
            ..Details::default()
        };
        let output = run_prompt(
            &mut details,
            &format!(
                "bad name\nmain\nnsec1refused\n{}\ninvalid\nws://127.0.0.1:1\n\n\n",
                path.display()
            ),
        );
        for en in [
            "account names use",
            "Save the secret key",
            "each relay must",
        ] {
            assert!(!output.contains(en), "{output}");
        }
        for ja in ["アカウント名には", "秘密鍵をファイルに保存", "リレーには"]
        {
            assert!(output.contains(ja), "{output}");
        }
    }

    #[test]
    fn prompts_in_order_default_name_derives_public_and_accepts_relay_lines() {
        let (_dir, path, secret, public) = fixture();
        let mut details = Details::default();
        let output = run_prompt(
            &mut details,
            &format!(
                "\n{}\nws://127.0.0.1:1\nws://127.0.0.1:2,ws://127.0.0.1:3\n\n\n",
                path.display()
            ),
        );
        assert!(output.find("Account name").unwrap() < output.find("Key file").unwrap());
        assert!(output.find("Key file").unwrap() < output.find("Relay URL").unwrap());
        assert!(!output.contains("Public key ("));
        assert!(!output.contains(&secret));
        let (name, value) = details.validate().unwrap();
        assert_eq!(name, "main");
        assert_eq!(value["publicKey"], public);
        assert_eq!(value["relays"].as_array().unwrap().len(), 3);
        assert_eq!(
            value["keyFile"],
            std::fs::canonicalize(&path).unwrap().to_str().unwrap()
        );
        assert!(!value.to_string().contains(&secret));
    }

    #[test]
    fn crlf_answers_do_not_leave_an_empty_answer_for_the_key_prompt() {
        let (_dir, path, _secret, public) = fixture();
        let mut details = Details::default();
        run_prompt(
            &mut details,
            &format!("crlf\r\n{}\r\nws://127.0.0.1:1\r\n\r\n\r\n", path.display()),
        );
        let (name, value) = details.validate().unwrap();
        assert_eq!(name, "crlf");
        assert_eq!(value["publicKey"], public);
        assert!(!value["keyFile"].is_null());
    }

    #[test]
    fn empty_source_reads_only_with_the_typed_public_key() {
        let (_dir, _path, _secret, public) = fixture();
        let mut details = Details::default();
        let output = run_prompt(
            &mut details,
            &format!("reader\n\n{public}\nws://127.0.0.1:1\n\n\n"),
        );
        assert!(output.contains("Read only"), "{output}");
        let (name, value) = details.validate().unwrap();
        assert_eq!(name, "reader");
        assert_eq!(value["publicKey"], public);
        assert!(value["keyFile"].is_null() && value["bunker"].is_null());
    }

    #[test]
    fn bunker_prompts_for_public_and_retries_invalid_fields_without_networking() {
        let (_dir, _path, _secret, public) = fixture();
        let uri = format!("bunker://{public}?relay=ws%3A%2F%2F127.0.0.1%3A1");
        let mut details = Details::default();
        let output = run_prompt(
            &mut details,
            &format!(
                "bad name\nbunker\n{uri}\ninvalid\n{public}\n\nhttps://invalid\nws://127.0.0.1:1\n\n\n"
            ),
        );
        assert!(output.find("Key file").unwrap() < output.find("Public key (").unwrap());
        assert!(output.find("Public key (").unwrap() < output.find("Relay URL").unwrap());
        assert!(output.contains("configure between 1 and 16"));
        assert!(output.contains("valid public key"));
        let (_, value) = details.validate().unwrap();
        assert_eq!(value["bunker"], uri);
        assert!(value["keyFile"].is_null());
    }

    #[test]
    fn supplied_flags_are_not_prompted_and_nonterminal_input_is_not_read() {
        let (_dir, path, _secret, public) = fixture();
        let mut details = Details {
            name: Some("given".into()),
            key_file: Some(path),
            relays: vec!["ws://127.0.0.1:1".into()],
            ..Details::default()
        };
        assert!(run_prompt(&mut details, "\n").contains("Search relays"));
        assert_eq!(details.public.as_deref(), Some(public.as_str()));
        let mut reader = Cursor::new("must not be read");
        let mut writer = Vec::new();
        assert_eq!(
            Details::default()
                .complete(&mut reader, &mut writer, false)
                .unwrap_err()
                .status,
            1
        );
        assert_eq!(reader.position(), 0);
        assert!(writer.is_empty());
        details.complete(&mut reader, &mut writer, false).unwrap();
    }

    #[test]
    fn pasted_nsec_and_hex_are_refused_without_disclosure_then_path_can_be_entered() {
        let (_dir, path, secret, _) = fixture();
        let nsec = Identifier::Secret([1; 32]).encode().unwrap();
        let mut details = Details::default();
        let output = run_prompt(
            &mut details,
            &format!(
                "\n{nsec}\n{secret}\n{}\nws://127.0.0.1:1\n\n\n",
                path.display()
            ),
        );
        assert!(output.contains(SAVE_KEY));
        assert!(!output.contains(&nsec));
        assert!(!output.contains(&secret));
        assert_eq!(details.key_file, Some(path));
        assert!(
            file_public(Path::new(&nsec))
                .unwrap_err()
                .error
                .contains(SAVE_KEY)
        );
    }

    #[test]
    fn eof_and_cancel_do_not_save_or_loop() {
        for input in ["", "main\n", "\x03", "\x04"] {
            assert!(
                Details::default()
                    .prompt(&mut Cursor::new(input), &mut Vec::new(), false)
                    .is_err()
            );
        }
    }

    #[test]
    fn file_formats_public_key_matching_and_relay_boundaries() {
        let (_dir, path, secret, public) = fixture();
        let mut details = Details {
            name: Some("test".into()),
            key_file: Some(path.clone()),
            public: Some(public.to_uppercase()),
            relays: vec!["ws://127.0.0.1:1".into()],
            bunker: None,
            search_relays: Vec::new(),
            lang: Lang::En,
            repaired: None,
        };
        assert_eq!(details.validate().unwrap().1["publicKey"], public);
        // Uppercase hexadecimal is still a 64-hex key; the event parser itself stays strict.
        std::fs::write(&path, "AB".repeat(32)).unwrap();
        let uppercase_key = k256::schnorr::SigningKey::from_slice(&[0xab; 32]).unwrap();
        assert_eq!(
            file_public(&path).unwrap(),
            hex::encode(uppercase_key.verifying_key().to_bytes())
        );
        let nsec = Identifier::Secret([1; 32]).encode().unwrap();
        std::fs::write(&path, format!("{nsec}\n")).unwrap();
        assert_eq!(file_public(&path).unwrap(), public);
        details.public = Some(hex::encode(
            k256::schnorr::SigningKey::from_slice(&[2; 32])
                .unwrap()
                .verifying_key()
                .to_bytes(),
        ));
        assert!(
            details
                .validate()
                .unwrap_err()
                .error
                .contains("does not match")
        );
        // The same mismatch is checked when the key path comes from a prompt.
        let mut prompted = Details {
            public: details.public.clone(),
            ..Details::default()
        };
        assert!(
            prompted
                .prompt(
                    &mut Cursor::new(format!("\n{}\n", path.display())),
                    &mut Vec::new(),
                    false
                )
                .unwrap_err()
                .error
                .contains("does not match")
        );
        details.public = None;
        for count in [0, 1, 16, 17] {
            details.relays = (0..count)
                .map(|i| format!("ws://127.0.0.1:{}", i + 1))
                .collect();
            assert_eq!(details.validate().is_ok(), (1..=16).contains(&count));
        }
        for invalid in [
            "not-a-key".into(),
            format!("{secret}\n{secret}"),
            "00".repeat(32),
            "x".repeat(1025),
        ] {
            std::fs::write(&path, &invalid).unwrap();
            let error = file_public(&path).unwrap_err();
            assert!(!error.error.contains(&invalid));
        }
    }

    #[test]
    fn missing_files_directories_and_on_unix_permissions_and_symlinks_are_refused() {
        let (dir, path, _, _) = fixture();
        assert!(file_public(&dir.path().join("missing")).is_err());
        assert!(file_public(dir.path()).is_err());
        #[cfg(unix)]
        {
            use std::os::unix::fs::{PermissionsExt, symlink};
            for mode in [0o644, 0o666, 0o700, 0o400] {
                std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
                assert!(file_public(&path).unwrap_err().error.contains("nstr login"));
            }
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
            let link = dir.path().join("link");
            symlink(&path, &link).unwrap();
            assert!(file_public(&link).unwrap_err().error.contains("symlink"));
        }
        assert!(file_public(&path).is_ok());
    }
}
