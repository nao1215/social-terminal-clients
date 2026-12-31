//! What the state leaves for the event loop, which owns the terminal, the
//! settings file and the sessions. The state has none of them, so it puts
//! each request here and the loop takes it once.
use crate::config::{Session, Settings};

#[derive(Debug, Clone, Default)]
pub(crate) struct Outbox {
    /// Text `c` put up for the terminal's clipboard.
    copy: Option<String>,
    /// Settings waiting to be written.
    settings: Option<Settings>,
    /// The account the list asked to switch to, by host. The loop reads its
    /// file and gives the worker its token.
    account_switch: Option<String>,
    /// The account the list asked to log out, by host.
    account_logout: Option<String>,
    /// The login just made, to save and use.
    logged_in: Option<Session>,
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

    /// Ask for `settings` to be written.
    pub(super) fn save(&mut self, settings: Settings) {
        self.settings = Some(settings);
    }

    /// The settings to write, once.
    pub(crate) fn take_settings(&mut self) -> Option<Settings> {
        self.settings.take()
    }

    /// Ask to switch to the account on `host`.
    pub(super) fn switch_account(&mut self, host: String) {
        self.account_switch = Some(host);
    }

    /// The account to switch to, by host, once.
    pub(crate) fn take_account_switch(&mut self) -> Option<String> {
        self.account_switch.take()
    }

    /// Ask to log the account on `host` out.
    pub(super) fn log_out(&mut self, host: String) {
        self.account_logout = Some(host);
    }

    /// The account to log out, by host, once.
    pub(crate) fn take_account_logout(&mut self) -> Option<String> {
        self.account_logout.take()
    }

    /// Hand over the login just made.
    pub(super) fn logged_in(&mut self, session: Session) {
        self.logged_in = Some(session);
    }

    /// The login just made, once.
    pub(crate) fn take_logged_in(&mut self) -> Option<Session> {
        self.logged_in.take()
    }
}
