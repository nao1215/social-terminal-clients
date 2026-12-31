//! What the state leaves for the event loop, which owns the terminal, the
//! settings file, the browser and the sessions. The state has none of them,
//! so it puts each request here and the loop takes it once.
use crate::config::Session;

#[derive(Debug, Clone, Default)]
pub(crate) struct Outbox {
    /// The address `c` copied, for the clipboard.
    copy: Option<String>,
    /// Whether the settings changed and are not saved yet.
    settings: bool,
    /// The account to use from now on.
    switch_to: Option<Session>,
    /// The server to log in to.
    login_host: Option<String>,
    /// The address of the login page to open in the browser.
    login_open: Option<String>,
    /// The server whose account to log out.
    logout_host: Option<String>,
}

impl Outbox {
    /// Put `text` up for the clipboard.
    pub(super) fn copy(&mut self, text: String) {
        self.copy = Some(text);
    }

    /// Take back the text put up for the clipboard.
    pub(super) fn drop_copy(&mut self) {
        self.copy = None;
    }

    /// The text to put on the clipboard, once.
    pub(crate) fn take_copy(&mut self) -> Option<String> {
        self.copy.take()
    }

    /// Note that the settings changed.
    pub(super) fn save_settings(&mut self) {
        self.settings = true;
    }

    /// Whether the settings are to be written, once.
    pub(super) fn take_settings(&mut self) -> bool {
        std::mem::take(&mut self.settings)
    }

    /// Ask to use `session` from now on.
    pub(super) fn switch_to(&mut self, session: Option<Session>) {
        self.switch_to = session;
    }

    /// The account to use from now on, once.
    pub(crate) fn take_switch(&mut self) -> Option<Session> {
        self.switch_to.take()
    }

    /// Ask to log in to `host`, or (`None`) no longer.
    pub(super) fn log_in(&mut self, host: Option<String>) {
        self.login_host = host;
    }

    /// The server to log in to, once.
    pub(crate) fn take_login(&mut self) -> Option<String> {
        self.login_host.take()
    }

    /// Ask to open the login page at `url`.
    pub(super) fn open_login(&mut self, url: String) {
        self.login_open = Some(url);
    }

    /// The login page to open, once.
    pub(crate) fn take_login_open(&mut self) -> Option<String> {
        self.login_open.take()
    }

    /// Ask to log the account on `host` out.
    pub(super) fn log_out(&mut self, host: String) {
        self.logout_host = Some(host);
    }

    /// The account to log out, by host, once.
    pub(crate) fn take_logout(&mut self) -> Option<String> {
        self.logout_host.take()
    }
}
