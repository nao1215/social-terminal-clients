//! Settings resolved once before command or full-screen dispatch.
use crate::config::{AccountStore, EnvLogin, Session};
use crate::error::Result;
use crate::{Cli, Command, cli};

/// What a command runs with.
pub(crate) struct ExecutionContext<'a> {
    pub dir: &'a std::path::Path,
    pub accounts: &'a AccountStore,
    /// The account `-a` named, or the one in use; for a command, the one
    /// `BSKY_IDENTIFIER` and `BSKY_APP_PASSWORD` logged in when both are set
    /// (with one alone, the saved login and a warning).
    pub session: Option<Session>,
    /// Whether `session` came from the environment: its tokens are kept in
    /// memory for this command and never saved.
    pub from_env: bool,
    pub service: &'a str,
    pub json: bool,
    pub lang: crate::i18n::Lang,
    /// Print the server's own objects in place of the shape.
    pub raw: bool,
}

impl<'a> ExecutionContext<'a> {
    pub(crate) fn new(
        cli: &Cli,
        dir: &'a std::path::Path,
        accounts: &'a AccountStore,
        service: &'a str,
    ) -> Result<Self> {
        let mut from_env = false;
        let session = match &cli.command {
            // Logout must still remove broken storage without loading it.
            Some(Command::Logout { .. }) => None,
            Some(Command::Other(cli::Command::Login { .. } | cli::Command::Accounts)) => {
                accounts.current()?
            }
            // The full-screen client keeps its logins on disk; the
            // environment is for the commands.
            Some(Command::Other(_)) => match crate::config::env_login() {
                EnvLogin::Whole(identifier, password) => {
                    from_env = true;
                    Some(env_session(service, &identifier, &password)?)
                }
                EnvLogin::Partial(warning) => {
                    warn(&warning);
                    crate::chosen_account(accounts, cli.account.as_deref())?
                }
                EnvLogin::Absent => crate::chosen_account(accounts, cli.account.as_deref())?,
            },
            None => crate::chosen_account(accounts, cli.account.as_deref())?,
        };
        Ok(Self {
            dir,
            accounts,
            session,
            from_env,
            service,
            json: cli.json || cli.raw,
            raw: cli.raw,
            lang: crate::i18n::current(),
        })
    }
}

/// Say on stderr, in one line, that the environment's login is not used.
fn warn(warning: &str) {
    use std::io::Write;
    #[expect(
        clippy::let_underscore_must_use,
        reason = "a warning on stderr; the command goes on whether it showed or not"
    )]
    let _: std::io::Result<()> = writeln!(
        std::io::stderr(),
        "{}",
        terminal_kit::text::drawable(&format!("warning: {warning}"))
    );
}

/// Log in with the handle and app password of the environment, saying
/// which variables to check when the server turns them down.
fn env_session(service: &str, identifier: &str, password: &str) -> Result<Session> {
    use crate::config::{APP_PASSWORD_ENV, IDENTIFIER_ENV};
    crate::api::login(service, identifier, password).map_err(|e| {
        if e.message().contains("AuthenticationRequired")
            || e.message().to_ascii_lowercase().contains("invalid identifier or password")
        {
            e.with_hint(format!(
                "check {IDENTIFIER_ENV} and {APP_PASSWORD_ENV}; make an app password in Settings > Privacy and security > App passwords"
            ))
        } else {
            e
        }
    })
}
