//! What the state leaves for the event loop, which owns the terminal, the
//! settings file and the sessions. The state has none of them, so it puts
//! each request here and the loop takes it once.
use crate::config::Settings;

#[derive(Debug, Clone, Default)]
pub(crate) struct Outbox {
    /// Text `c` put up for the terminal's clipboard.
    copy: Option<String>,
    /// Settings waiting to be written.
    settings: Option<Settings>,
    /// What to say once the settings are written.
    save_note: Option<String>,
    /// The account the list asked to switch to. The loop reads its session
    /// and gives it to the worker before anything is loaded for it.
    account_switch: Option<String>,
    /// The account the list asked to log out.
    account_logout: Option<String>,
    /// Pictures turned on (`true`) or off on the settings screen.
    pictures: Option<bool>,
}

impl Outbox {
    /// Put `text` up for the clipboard.
    pub(super) fn copy(&mut self, text: String) {
        self.copy = Some(text);
    }

    /// The text to put on the clipboard, once.
    pub(crate) fn take_copy(&mut self) -> Option<String> {
        self.copy.take()
    }

    /// Ask for `settings` to be written, saying `note` once they are.
    pub(super) fn save(&mut self, settings: Settings, note: String) {
        self.settings = Some(settings);
        self.save_note = Some(note);
    }

    /// The settings to write, once.
    pub(crate) fn take_settings(&mut self) -> Option<Settings> {
        self.settings.take()
    }

    /// What to say now that the settings were written, once.
    pub(super) fn take_save_note(&mut self) -> Option<String> {
        self.save_note.take()
    }

    /// Ask to switch to account `did`.
    pub(super) fn switch_account(&mut self, did: String) {
        self.account_switch = Some(did);
    }

    /// The account to switch to, once.
    pub(crate) fn take_account_switch(&mut self) -> Option<String> {
        self.account_switch.take()
    }

    /// Ask to log account `did` out.
    pub(super) fn log_out(&mut self, did: String) {
        self.account_logout = Some(did);
    }

    /// The account to log out, once.
    pub(crate) fn take_account_logout(&mut self) -> Option<String> {
        self.account_logout.take()
    }

    /// Ask to turn pictures on (`true`) or off.
    pub(super) fn pictures(&mut self, on: bool) {
        self.pictures = Some(on);
    }

    /// Whether to turn pictures on or off, once.
    pub(crate) fn take_pictures(&mut self) -> Option<bool> {
        self.pictures.take()
    }
}
