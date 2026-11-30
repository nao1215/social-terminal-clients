//! Run settings shared by commands and the full-screen client.
use crate::config::{AccountStore, Session};
use crate::error::Result;

/// What a command runs with.
pub(crate) struct ExecutionContext {
    /// The server `--host` names, else that of the account in use.
    pub origin: String,
    pub json: bool,
    pub lang: crate::i18n::Lang,
    pub show_filtered: bool,
    /// Whether `--host` (or `MSTDN_HOST`) named the server.
    pub host_given: bool,
    /// The saved logins, or why there is no config directory to keep them.
    pub accounts: Result<AccountStore>,
    /// The token `MSTDN_TOKEN` holds: used on `origin` in place of a saved
    /// login.
    pub env_token: Option<String>,
    pub selected: Option<Session>,
}
