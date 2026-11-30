//! Normalize run settings before command or full-screen dispatch.
use crate::{Cli, commands::Command, error::Result};
use terminal_kit::i18n::Lang;

pub(crate) struct ExecutionContext {
    pub account: Option<String>,
    pub json: bool,
    pub lang: Lang,
    pub relays: Vec<String>,
}

impl ExecutionContext {
    pub(crate) fn from_cli(cli: Cli) -> Result<(Self, Option<Command>)> {
        let json = cli.json;
        let (command, relays) = match cli.command {
            Some(command) => {
                let mut command = command.with_relays(cli.relays)?;
                let relays = command.take_read_relays();
                (Some(command), relays)
            }
            None => (None, cli.relays),
        };
        Ok((
            Self {
                account: cli.account,
                json,
                lang: crate::login::locale_lang(),
                relays,
            },
            command,
        ))
    }
}
