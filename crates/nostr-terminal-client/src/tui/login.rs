//! First-run and Accounts login form. Validation never contacts a relay or signer.
use crate::{accounts, error::Result, login::Details};
use crossterm::{
    event::{EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute,
};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    widgets::{Block, BorderType, Clear, Paragraph, Wrap},
};
use std::{io, time::Duration};
use terminal_kit::{
    events::Input,
    i18n::Lang,
    input::TextInput,
    n, screen,
    theme::{self, Theme},
};

pub(super) struct Form {
    pub(super) visitor: bool,
    fields: [TextInput; 5],
    focus: usize,
    message: String,
    repaired: Option<std::path::PathBuf>,
    browser: Option<terminal_kit::files::Browser>,
    /// Characters arriving until then belong to a refused secret. Consoles
    /// without bracketed paste (Windows) deliver a paste one key at a time.
    swallow_until: Option<std::time::Instant>,
}
/// Longer than the gap between keys of one paste, shorter than a person's pause.
const SWALLOW: Duration = Duration::from_millis(300);

pub(super) enum Action {
    None,
    Cancel,
    Quit,
    Saved(String),
}

impl Form {
    pub(super) fn new(account: Option<&str>) -> Self {
        Self {
            visitor: account.is_none(),
            fields: [
                TextInput::single(&account.map_or_else(accounts::unused_name, str::to_owned)),
                TextInput::single(""),
                TextInput::single(""),
                TextInput::single(""),
                TextInput::single(""),
            ],
            focus: 0,
            message: String::new(),
            repaired: None,
            browser: None,
            swallow_until: None,
        }
    }
    fn bunker(&self) -> bool {
        self.fields[1].text().trim().starts_with("bunker://")
    }
    /// An empty source reads without signing, so the public key is typed.
    fn read_only(&self) -> bool {
        self.fields[1].text().trim().is_empty()
    }
    fn needs_public(&self) -> bool {
        self.bunker() || self.read_only()
    }
    fn details(&mut self) -> Result<Details> {
        let mut details = Details {
            name: Some(self.fields[0].text().trim().into()),
            relays: crate::login::relays(&self.fields[3].text()),
            search_relays: crate::login::relays(&self.fields[4].text()),
            ..Details::default()
        };
        if !self.read_only() {
            let result = details.source(&self.fields[1].text());
            if details.repaired.is_some() {
                self.repaired = details.repaired.take();
            }
            result?;
        }
        if self.needs_public() || !self.fields[2].is_empty() {
            details.public = Some(self.fields[2].text().trim().into());
        }
        Ok(details)
    }
    fn validate_field(&mut self) -> Result<()> {
        match self.focus {
            0 => {
                if accounts::exists(self.fields[0].text().trim())? {
                    return Err(crate::error::Error::usage(accounts::TAKEN));
                }
            }
            1 if self.read_only() => {}
            1 => {
                let mut details = Details::default();
                let result = details.source(&self.fields[1].text());
                if details.repaired.is_some() {
                    self.repaired = details.repaired.take();
                }
                result?;
                if let Some(public) = details.public {
                    let npub = crate::output::user(&public)?["username"]
                        .as_str()
                        .map_or(public.clone(), str::to_owned);
                    self.fields[2] = TextInput::single(&npub);
                }
            }
            2 => {
                crate::login::public(&self.fields[2].text())?;
            }
            3 => {
                crate::config::relay_urls(crate::login::relays(&self.fields[3].text()))?;
            }
            _ if !self.fields[4].text().trim().is_empty() => {
                crate::config::relay_urls(crate::login::relays(&self.fields[4].text()))?;
            }
            _ => {}
        }
        Ok(())
    }
    pub(super) fn paste(&mut self, value: &str) {
        if self.browser.is_some() {
            return;
        }
        if (self.focus == 1 || value.trim().starts_with("nsec"))
            && let Err(e) = crate::login::refuse_secret(value)
        {
            self.message = e.error;
            return;
        }
        let value = if self.focus >= 3 {
            value.replace(['\r', '\n'], ",")
        } else {
            value.to_owned()
        };
        self.fields[self.focus].insert_str(&value);
        if self.focus == 1 {
            self.fields[2] = TextInput::single("");
        }
        self.message.clear();
    }
    pub(super) fn key(&mut self, key: KeyEvent) -> Action {
        if key.kind == KeyEventKind::Release {
            return Action::None;
        }
        if let Some(browser) = &mut self.browser {
            match browser.key(key) {
                terminal_kit::files::Action::Choose(paths) => {
                    self.browser = None;
                    if let Some(path) = paths.first() {
                        self.fields[1] = TextInput::single(&crate::login::home_relative(path));
                        self.fields[2] = TextInput::single("");
                        match self.validate_field() {
                            Ok(()) => {
                                self.message.clear();
                                self.focus = 3;
                            }
                            Err(e) => self.message = e.error,
                        }
                    }
                }
                terminal_kit::files::Action::Close => self.browser = None,
                terminal_kit::files::Action::None => (),
            }
            return Action::None;
        }
        if self.focus == 1
            && key.code == KeyCode::Char('o')
            && key.modifiers.contains(KeyModifiers::CONTROL)
        {
            let value = self.fields[1].text();
            let path = terminal_kit::files::expand_home(value.trim());
            let dir = if value.trim().is_empty() || self.bunker() {
                dirs::home_dir().unwrap_or_else(|| std::path::PathBuf::from("."))
            } else if path.is_dir() {
                path
            } else {
                path.parent()
                    .filter(|p| !p.as_os_str().is_empty())
                    .unwrap_or_else(|| std::path::Path::new("."))
                    .to_path_buf()
            };
            self.browser = Some(terminal_kit::files::Browser::open_file(&dir));
            return Action::None;
        }
        if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
            return Action::Quit;
        }
        if key.code == KeyCode::Esc {
            return Action::Cancel;
        }
        if (key.code == KeyCode::Char('s') && key.modifiers.contains(KeyModifiers::CONTROL))
            || (key.code == KeyCode::Enter && self.focus >= 3)
        {
            let result = self
                .details()
                .and_then(|d| d.validate())
                .and_then(|(name, value)| {
                    accounts::add(Some(&name), value)?;
                    Ok(name)
                });
            match result {
                Ok(name) => return Action::Saved(name),
                Err(e) => self.message = e.error,
            }
        } else if matches!(key.code, KeyCode::Tab | KeyCode::Enter | KeyCode::Down) {
            match self.validate_field() {
                Ok(()) => {
                    self.focus = (self.focus + 1) % self.fields.len();
                    if self.focus == 2 && !self.needs_public() {
                        self.focus = 3;
                    }
                    self.message.clear();
                }
                Err(e) => self.message = e.error,
            }
        } else if matches!(key.code, KeyCode::BackTab | KeyCode::Up) {
            self.focus = (self.focus + self.fields.len() - 1) % self.fields.len();
            if self.focus == 2 && !self.needs_public() {
                self.focus = 1;
            }
            self.message.clear();
        } else {
            if let KeyCode::Char(_) = key.code
                && !key.modifiers.contains(KeyModifiers::CONTROL)
                && self
                    .swallow_until
                    .is_some_and(|until| std::time::Instant::now() < until)
            {
                self.swallow_until = Some(std::time::Instant::now() + SWALLOW);
                return Action::None;
            }
            self.swallow_until = None;
            self.fields[self.focus].handle_key(key);
            if self.focus == 1 {
                self.fields[2] = TextInput::single("");
            }
            if self.focus == 1
                && let Err(e) = crate::login::refuse_secret(&self.fields[self.focus].text())
            {
                self.fields[self.focus] = TextInput::single("");
                self.message = e.error;
                self.swallow_until = Some(std::time::Instant::now() + SWALLOW);
            } else {
                self.message.clear();
            }
        }
        Action::None
    }
    pub(super) fn draw(&self, frame: &mut Frame, area: Rect, language: &str, theme: &Theme) {
        let lang = Lang::from_code(language).unwrap_or(Lang::En);
        let t = |s| crate::i18n::CATALOG.t(lang, s);
        let outer = area;
        let width = area.width.min(100);
        let height = area.height.min(30);
        let area = Rect::new(
            area.x + (area.width - width) / 2,
            area.y + (area.height - height) / 2,
            width,
            height,
        );
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(theme.accent())
            .style(theme.base())
            .title(t(n!("Log in to Nostr")));
        let inner = block.inner(area);
        frame.render_widget(Clear, area);
        frame.render_widget(block, area);
        if inner.height < 12 {
            frame.render_widget(Paragraph::new(t(n!("Terminal too small"))), inner);
            return;
        }
        // Wrapped by display cells, so wide characters never run into the border.
        let intro_lines: Vec<String> = t(crate::login::INTRO)
            .lines()
            .flat_map(|line| terminal_kit::text::wrap(line, usize::from(inner.width.max(1))))
            .collect();
        let room = inner.height.saturating_sub(15);
        let [intro, fields, message, hints] = Layout::vertical([
            Constraint::Length((intro_lines.len() as u16 + 1).min(room)),
            Constraint::Length(10),
            Constraint::Min(2),
            Constraint::Length(3),
        ])
        .areas(inner);
        frame.render_widget(
            Paragraph::new(intro_lines.join("\n")).style(theme.dim()),
            intro,
        );
        let labels = [
            n!("Account name"),
            n!("Key file path or bunker URI"),
            if self.bunker() {
                n!("Your account's public key (the npub on your profile)")
            } else if self.read_only() {
                n!("Public key to read only (npub); empty key file above")
            } else {
                n!("Public key (derived from key file)")
            },
            n!("Relays (1–16, comma separated, such as wss://relay.damus.io)"),
            n!("Search relays (optional; empty uses reading relays)"),
        ];
        for (i, label) in labels.iter().enumerate() {
            let y = fields.y + i as u16 * 2;
            let focused = i == self.focus;
            frame.render_widget(
                Paragraph::new(format!(" {}", t(label))).style(if focused {
                    theme.accent()
                } else {
                    theme.dim()
                }),
                Rect::new(fields.x, y, fields.width, 1),
            );
            frame.render_widget(
                Paragraph::new("›").style(theme.accent()),
                Rect::new(fields.x + 1, y + 1, 1, 1),
            );
            let field = Rect::new(fields.x + 3, y + 1, fields.width.saturating_sub(4), 1);
            // Reveal only a locally validated path when leaving the source field.
            if i == 1 && !focused && !self.fields[2].is_empty() && !self.bunker() {
                terminal_kit::view::draw_single_input(
                    frame,
                    field,
                    &TextInput::single(&self.fields[1].text()),
                    false,
                );
            } else {
                terminal_kit::view::draw_single_input(frame, field, &self.fields[i], focused);
            }
        }
        // The permission notice is news, not a problem; only errors are red.
        let mut lines = Vec::new();
        if let Some(path) = &self.repaired {
            lines.push(ratatui::text::Line::styled(
                crate::login::private_message(lang, path),
                theme.accent(),
            ));
        }
        if !self.message.is_empty() {
            lines.push(ratatui::text::Line::styled(
                t(&self.message).to_owned(),
                theme.error(),
            ));
        }
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), message);
        let hint = if self.visitor {
            n!(
                "tab / shift+tab field · enter next field, saves on Relays\nctrl+o browse · ctrl+s save · esc read without an account · ctrl+c quit"
            )
        } else {
            n!(
                "tab / shift+tab field · enter next field, saves on Relays\nctrl+o browse · ctrl+s save · ctrl+u clear · esc cancel"
            )
        };
        frame.render_widget(
            Paragraph::new(t(hint))
                .style(theme.dim())
                .wrap(Wrap { trim: false }),
            hints,
        );
        if let Some(browser) = &self.browser {
            // Keep the form border, without clipped text beside the browser.
            frame.render_widget(Clear, inner);
            browser.clone().draw(
                frame,
                outer,
                &mut terminal_kit::media::images::Images::none(),
                theme,
                if lang == Lang::Ja {
                    super::keys::browser_ja
                } else {
                    |s| s
                },
            );
        }
    }
}

pub(super) fn configure(account: Option<&str>, lang: terminal_kit::i18n::Lang) -> Result<Action> {
    let preferences =
        super::settings::Settings::load(&crate::config::config_dir()?.join("settings.json"))?;
    let (_, theme) = theme::chosen(
        preferences.theme.as_deref(),
        theme::color_depth(|key| std::env::var(key).ok()),
    );
    let language = preferences
        .language
        .as_deref()
        .and_then(terminal_kit::locale::language_code)
        .unwrap_or(lang.code());
    let mut terminal = screen::init_terminal().map_err(super::terminal_error)?;
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        execute!(io::stdout(), EnableBracketedPaste).map_err(super::terminal_error)?;
        let mut form = Form::new(account);
        form.visitor = account.is_none() && accounts::list()?.is_empty();
        let mut input = Input::new().map_err(super::terminal_error)?;
        loop {
            terminal
                .draw(|frame| form.draw(frame, frame.area(), language, &theme))
                .map_err(super::terminal_error)?;
            match input
                .next(Duration::from_millis(30))
                .map_err(super::terminal_error)?
            {
                Some(Event::Key(key)) => match form.key(key) {
                    action @ (Action::Cancel | Action::Quit | Action::Saved(_)) => {
                        return Ok(action);
                    }
                    Action::None => (),
                },
                Some(Event::Paste(value)) => form.paste(&value),
                _ => (),
            }
        }
    }));
    let restored = screen::restore_terminal().map_err(super::terminal_error);
    match (result, restored) {
        (Ok(Err(e)), _) | (_, Err(e)) => Err(e),
        (Ok(Ok(done)), Ok(())) => Ok(done),
        (Err(panic), Ok(())) => std::panic::resume_unwind(panic),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    #[test]
    fn contract_form_offers_optional_search_relays() {
        let form = Form::new(Some("reader"));
        assert!(
            screen(&form, "en", 120, 32)
                .contains("Search relays (optional; empty uses reading relays)")
        );
        assert!(screen(&form, "ja", 120, 32).contains("検索リレー"));
    }

    #[test]
    fn contract_form_and_cli_details_save_the_same_search_relays() {
        let public = "76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742";
        let mut form = Form::new(Some("reader"));
        form.fields[2] = TextInput::single(public);
        form.fields[3] = TextInput::single("ws://127.0.0.1:1234");
        form.focus = 3;
        form.key(KeyEvent::from(KeyCode::Tab));
        assert_eq!(form.focus, 4);
        form.paste("ws://127.0.0.1:5678\nws://127.0.0.1:5679");
        let details = Details {
            name: Some("reader".into()),
            public: Some(public.into()),
            relays: vec!["ws://127.0.0.1:1234".into()],
            search_relays: vec!["ws://127.0.0.1:5678".into(), "ws://127.0.0.1:5679".into()],
            ..Details::default()
        };
        assert_eq!(
            form.details().unwrap().validate().unwrap(),
            details.validate().unwrap()
        );
        form.fields[4] = TextInput::single("https://invalid");
        assert!(form.details().unwrap().validate().is_err());
        form.fields[4] = TextInput::single("");
        let (_, saved) = form.details().unwrap().validate().unwrap();
        assert_eq!(saved["searchRelays"], saved["relays"]);
    }

    fn screen(form: &Form, language: &str, width: u16, height: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let (_, theme) = theme::chosen(None, theme::ColorDepth::TrueColor);
        terminal
            .draw(|f| form.draw(f, f.area(), language, &theme))
            .unwrap();
        let buffer = terminal.backend().buffer();
        let mut text = String::new();
        for y in 0..height {
            let mut x = 0;
            while x < width {
                let symbol = buffer[(x, y)].symbol();
                text.push_str(symbol);
                x += terminal_kit::text::cells(symbol).max(1) as u16;
            }
            text.push('\n');
        }
        text
    }
    fn next(form: &mut Form) {
        form.key(KeyEvent::from(KeyCode::Enter));
    }

    #[test]
    fn first_login_explains_escape_reads_without_an_account() {
        let form = Form::new(None);
        assert!(screen(&form, "en", 120, 32).contains("esc read without an account"));
        assert!(screen(&form, "ja", 120, 32).contains("esc アカウントなしで読む"));
    }

    #[test]
    fn empty_key_enter_advances_to_public_key() {
        let mut form = Form::new(None);
        next(&mut form);
        next(&mut form);
        assert!(form.browser.is_none());
        assert_eq!(form.focus, 2);
    }

    #[test]
    fn browser_selects_key_derives_npub_and_cancel_keeps_form() {
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        let config = crate::config::Config::test_key(&key, dir.path());
        let mut form = Form::new(None);
        next(&mut form);
        form.paste(dir.path().to_str().unwrap());
        form.key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL));
        let rendered = screen(&form, "en", 100, 28);
        assert!(rendered.contains("Choose a file"));
        assert!(!rendered.contains("Attach pictures"));
        // The browser starts on the first file, after the parent directory.
        next(&mut form);
        assert!(form.browser.is_none());
        assert_eq!(form.focus, 3);
        assert_eq!(
            crate::login::public(&form.fields[2].text()).unwrap(),
            config.public
        );
        form.focus = 1;
        form.fields[1] = TextInput::single("");
        form.key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL));
        assert!(form.browser.is_some());
        assert!(matches!(
            form.key(KeyEvent::from(KeyCode::Esc)),
            Action::None
        ));
        assert!(form.browser.is_none());
        assert!(form.fields[1].is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn form_repairs_key_permissions_and_keeps_notice_after_validation() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("key");
        std::fs::write(&path, "01".repeat(32)).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        let mut form = Form::new(None);
        next(&mut form);
        form.paste(path.to_str().unwrap());
        next(&mut form);
        assert_eq!(
            std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert!(screen(&form, "en", 120, 30).contains("readable by you only (600)."));
        assert!(screen(&form, "ja", 120, 30).contains("自分だけが読めるようにしました（600）"));
        assert!(!form.fields[2].is_empty());
    }

    #[test]
    fn japanese_form_has_no_english_sentences_in_intro_labels_hints_or_errors() {
        let mut form = Form::new(None);
        for error in [
            "",
            crate::login::SAVE_KEY,
            "configure between 1 and 16 relays",
            "Cannot inspect key file; check that it exists and is readable.",
            "keyFile must be a regular file, not a symlink",
            "Enter a valid public key as hex, npub or nprofile.",
        ] {
            form.message = error.into();
            let rendered = screen(&form, "ja", 120, 32);
            for english in [
                "Your account",
                "nstr reads",
                "Or use",
                "Relays are",
                "Account name",
                "Key file path",
                "Public key",
                "comma separated",
                "browse",
                "save",
                "quit",
                "next",
            ] {
                assert!(!rendered.contains(english), "{rendered}");
            }
            if !error.is_empty() {
                assert!(!rendered.contains(error), "{rendered}");
            }
            for japanese in [
                "鍵のペア",
                "Nostr アプリ",
                "秘密鍵は送信しません",
                "遠隔署名",
                "送受信するサーバー",
                "ctrl+o ファイル選択",
            ] {
                assert!(rendered.contains(japanese), "{rendered}");
            }
        }
        let dir = tempfile::tempdir().unwrap();
        form.focus = 1;
        form.fields[1] = TextInput::single(dir.path().to_str().unwrap());
        form.key(KeyEvent::new(KeyCode::Char('o'), KeyModifiers::CONTROL));
        let rendered = screen(&form, "ja", 120, 32);
        for english in [
            "Choose a file",
            "move",
            "choose",
            "parent",
            "hidden",
            "cancel",
        ] {
            assert!(!rendered.contains(english), "{rendered}");
        }
        assert!(rendered.contains("ファイルを選択"));
        assert!(rendered.contains("隠し項目"));
    }

    #[test]
    fn form_derives_public_skips_readonly_field_and_validates_before_save() {
        let dir = tempfile::tempdir().unwrap();
        let key = k256::schnorr::SigningKey::from_slice(&[1; 32]).unwrap();
        let config = crate::config::Config::test_key(&key, dir.path());
        let mut form = Form::new(None);
        next(&mut form);
        assert_eq!(form.focus, 1);
        form.paste(dir.path().join("key").to_str().unwrap());
        next(&mut form);
        assert_eq!(form.focus, 3);
        assert_eq!(
            crate::login::public(&form.fields[2].text()).unwrap(),
            config.public
        );
        assert!(form.fields[2].text().starts_with("npub1"));
        next(&mut form);
        assert!(form.message.contains("1 and 16"));
        form.paste("ws://127.0.0.1:1\nws://127.0.0.1:2");
        let (_, value) = form.details().unwrap().validate().unwrap();
        assert_eq!(value["relays"].as_array().unwrap().len(), 2);
        form.key(KeyEvent::new(KeyCode::BackTab, KeyModifiers::SHIFT));
        assert_eq!(form.focus, 1);
        // A changed file is checked again when saving, even after it was derived.
        std::fs::write(dir.path().join("key"), "invalid-secret").unwrap();
        form.key(KeyEvent::new(KeyCode::Char('s'), KeyModifiers::CONTROL));
        assert!(form.message.contains("one hex or nsec"));
        assert!(!screen(&form, "en", 90, 25).contains("invalid-secret"));
    }

    #[test]
    fn bunker_public_is_editable_and_pasted_secrets_never_render() {
        let public = hex::encode(
            k256::schnorr::SigningKey::from_slice(&[1; 32])
                .unwrap()
                .verifying_key()
                .to_bytes(),
        );
        let secret = crate::api::nip19::Identifier::Secret([1; 32])
            .encode()
            .unwrap();
        let mut form = Form::new(None);
        next(&mut form);
        form.paste(&secret);
        assert!(form.fields[1].is_empty());
        assert!(screen(&form, "en", 100, 25).contains("Save the secret key in a file"));
        assert!(!screen(&form, "en", 100, 25).contains(&secret));
        form.paste(&format!("bunker://{public}?relay=ws%3A%2F%2F127.0.0.1%3A1"));
        next(&mut form);
        assert_eq!(form.focus, 2);
        form.paste(&public);
        next(&mut form);
        assert_eq!(form.focus, 3);
        form.paste("ws://127.0.0.1:1");
        assert!(form.details().unwrap().validate().is_ok());
        form.key(KeyEvent::from(KeyCode::Tab));
        assert_eq!(form.focus, 4);
        form.key(KeyEvent::from(KeyCode::Tab));
        next(&mut form);
        next(&mut form);
        assert_eq!(form.focus, 2);
        assert_eq!(form.fields[2].text(), public);
        assert!(matches!(
            form.key(KeyEvent::from(KeyCode::Esc)),
            Action::Cancel
        ));
    }

    #[test]
    fn a_secret_typed_key_by_key_is_refused_without_keeping_its_rest() {
        let mut form = Form::new(Some("main"));
        next(&mut form);
        for c in "nsec1do-not-display-this-secret".chars() {
            form.key(KeyEvent::from(KeyCode::Char(c)));
        }
        assert!(form.fields[1].is_empty(), "{}", form.fields[1].text());
        assert!(form.message.contains("Save the secret key"));
        form.swallow_until = None;
        form.key(KeyEvent::from(KeyCode::Char('k')));
        assert_eq!(form.fields[1].text(), "k");
    }

    #[test]
    fn english_japanese_and_small_forms_render_labels_hints_and_errors() {
        let mut form = Form::new(None);
        for (lang, labels) in [
            (
                "en",
                [
                    "Log in to Nostr",
                    "Account name",
                    "ctrl+s save",
                    "Public key to read only",
                ],
            ),
            (
                "ja",
                [
                    "Nostr にログイン",
                    "アカウント名",
                    "ctrl+s 保存",
                    "読むだけのときの公開鍵",
                ],
            ),
        ] {
            for (width, height) in [(100, 26), (80, 20)] {
                let rendered = screen(&form, lang, width, height);
                for label in labels {
                    assert!(rendered.contains(label), "{label}: {rendered}");
                }
            }
        }
        next(&mut form);
        form.key(KeyEvent::from(KeyCode::Tab));
        // An empty source reads only, so the public key is asked for next.
        assert_eq!(form.focus, 2);
        assert!(screen(&form, "ja", 100, 26).contains("読むだけのときの公開鍵"));
        for size in [(0, 0), (20, 6), (32, 16)] {
            let _screen = screen(&form, "en", size.0, size.1);
        }
    }

    #[test]
    fn accounts_a_opens_the_form_and_paste_reaches_it() {
        let mut app = crate::tui::app::App::new(
            "01".repeat(32),
            1,
            super::super::settings::Settings::default(),
            theme::ColorDepth::TrueColor,
        );
        app.key(KeyEvent::from(KeyCode::Char('A')));
        app.key(KeyEvent::from(KeyCode::Char('a')));
        assert!(matches!(
            app.extra.dialog,
            Some(super::super::extras::Dialog::Login(_))
        ));
        app.key(KeyEvent::from(KeyCode::Enter));
        app.paste("nsec1never-show-this");
        let Some(super::super::extras::Dialog::Login(form)) = &app.extra.dialog else {
            panic!()
        };
        assert_eq!(form.message, crate::login::SAVE_KEY);
        assert!(form.fields[1].is_empty());
        app.key(KeyEvent::from(KeyCode::Esc));
        assert!(app.extra.dialog.is_none());
    }
}
