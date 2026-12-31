//! Local settings edits. Environment overrides remain visible and read-only.
use super::{App, KeyCode, KeyEvent, Overlay, THEMES, TextInput, n, t};

impl App {
    pub(crate) fn inline_video(&self) -> bool {
        terminal_kit::media::inline::preference(
            std::env::var("MSTDN_INLINE_VIDEO").ok().as_deref(),
            self.settings.as_ref().and_then(|s| s.inline_video),
            self.kitty_graphics,
        )
    }

    fn fixed_setting(row: usize) -> Option<String> {
        if row == 4 {
            return std::env::var("MSTDN_INLINE_VIDEO")
                .ok()
                .filter(|s| terminal_kit::media::inline::override_value(Some(s)).is_some());
        }
        let key = match row {
            2 => crate::download::DOWNLOAD_DIR_ENV,
            3 => crate::browser::BROWSER_ENV,
            _ => return None,
        };
        std::env::var(key).ok().filter(|v| !v.trim().is_empty())
    }

    pub(crate) fn settings_rows(&self) -> Vec<String> {
        let mut rows = vec![
            format!("{}: {}", t("Theme"), THEMES[self.theme_index].name),
            format!("{}: {}", t("Language"), crate::i18n::current().code()),
        ];
        for (row, label, saved) in [
            (
                2,
                n!("Download folder"),
                self.settings
                    .as_ref()
                    .and_then(|s| s.download_dir.as_deref()),
            ),
            (
                3,
                n!("Browser"),
                self.settings.as_ref().and_then(|s| s.browser.as_deref()),
            ),
        ] {
            let fixed = Self::fixed_setting(row);
            rows.push(format!(
                "{}: {}{}",
                t(label),
                fixed.as_deref().or(saved).unwrap_or(t("default")),
                if fixed.is_some() {
                    t(" (environment)")
                } else {
                    ""
                }
            ));
        }
        rows.push(format!(
            "{}: {}{}",
            t("Inline video"),
            t(if self.inline_video() { "on" } else { "off" }),
            if Self::fixed_setting(4).is_some() {
                " (MSTDN_INLINE_VIDEO)"
            } else {
                ""
            }
        ));
        rows.push(format!(
            "{}: {}",
            t("Check for new posts"),
            t(
                if self.settings.as_ref().and_then(|s| s.check_new_posts) != Some(false) {
                    "on"
                } else {
                    "off"
                }
            )
        ));
        rows.push(format!(
            "{}: {}",
            t("Mouse"),
            t(if self.mouse_enabled() { "on" } else { "off" })
        ));
        rows
    }

    pub(super) fn settings_key(&mut self, key: KeyEvent, mut selected: usize) {
        match key.code {
            KeyCode::Esc | KeyCode::Char('q' | 's') => return,
            KeyCode::Char('j') | KeyCode::Down => selected = (selected + 1) % 7,
            KeyCode::Char('k') | KeyCode::Up => selected = (selected + 6) % 7,
            KeyCode::Enter | KeyCode::Char(' ') => {
                if Self::fixed_setting(selected).is_some() {
                    self.say(t("set by the environment for this run"));
                } else if selected == 6 {
                    if let Some(s) = &mut self.settings {
                        s.mouse = Some(s.mouse == Some(false));
                        self.outbox.save_settings();
                    }
                } else if selected == 5 {
                    if let Some(s) = &mut self.settings {
                        s.check_new_posts = Some(s.check_new_posts == Some(false));
                        self.outbox.save_settings();
                    }
                } else if selected == 4 {
                    let on = !self.inline_video();
                    if let Some(s) = &mut self.settings {
                        s.inline_video = Some(on);
                        self.outbox.save_settings();
                    } else {
                        self.say(t("settings cannot be saved this run"));
                    }
                } else if selected < 2 {
                    self.settings_return = true;
                    self.overlay = Some(if selected == 0 {
                        Overlay::Themes {
                            selected: self.theme_index,
                            before: self.theme_index,
                        }
                    } else {
                        Overlay::Languages {
                            selected: usize::from(crate::i18n::current() == crate::i18n::Lang::Ja),
                        }
                    });
                    return;
                } else {
                    let value = self
                        .settings
                        .as_ref()
                        .and_then(|s| {
                            if selected == 2 {
                                s.download_dir.as_deref()
                            } else {
                                s.browser.as_deref()
                            }
                        })
                        .unwrap_or("");
                    self.overlay = Some(Overlay::SettingText {
                        row: selected,
                        input: TextInput::single(value),
                    });
                    return;
                }
            }
            KeyCode::Char('x') if Self::fixed_setting(selected).is_none() => {
                if let Some(s) = &mut self.settings {
                    match selected {
                        0 => s.theme = None,
                        1 => s.language = None,
                        2 => s.download_dir = None,
                        3 => s.browser = None,
                        5 => s.check_new_posts = None,
                        6 => s.mouse = None,
                        _ => s.inline_video = None,
                    }
                    self.apply_settings(self.settings.clone(), self.depth);
                    self.outbox.save_settings();
                }
            }
            _ => {}
        }
        self.overlay = Some(Overlay::Settings { selected });
    }

    pub(super) fn setting_text_key(&mut self, key: KeyEvent, row: usize, mut input: TextInput) {
        match key.code {
            KeyCode::Esc => self.overlay = Some(Overlay::Settings { selected: row }),
            KeyCode::Enter => {
                if let Some(s) = &mut self.settings {
                    let text = input.text().trim().to_string();
                    let value = (!text.is_empty()).then_some(text);
                    if row == 2 {
                        s.download_dir = value;
                    } else {
                        s.browser = value;
                    }
                    self.outbox.save_settings();
                } else {
                    self.say(t("settings cannot be saved this run"));
                }
                self.overlay = Some(Overlay::Settings { selected: row });
            }
            _ => {
                input.handle_key(key);
                self.overlay = Some(Overlay::SettingText { row, input });
            }
        }
    }
}
