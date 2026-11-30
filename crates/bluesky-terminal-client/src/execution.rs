//! Settings resolved once before command or full-screen dispatch.
use crate::config::{AccountStore, Session};
use crate::error::Result;
use crate::{Cli, Command, cli};

/// What a command runs with.
pub(crate) struct ExecutionContext<'a> {
    pub dir: &'a std::path::Path,
    pub accounts: &'a AccountStore,
    /// The account `-a` named, or the one in use.
    pub session: Option<Session>,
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
        let session = match &cli.command {
            // Logout must still remove broken storage without loading it.
            Some(Command::Logout { .. }) => None,
            Some(Command::Other(cli::Command::Login { .. } | cli::Command::Accounts)) => {
                accounts.current()?
            }
            _ => crate::chosen_account(accounts, cli.account.as_deref())?,
        };
        Ok(Self {
            dir,
            accounts,
            session,
            service,
            json: cli.json || cli.raw,
            raw: cli.raw,
            lang: crate::i18n::current(),
        })
    }
}
