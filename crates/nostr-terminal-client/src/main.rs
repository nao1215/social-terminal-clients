//! nstr: Nostr commands and a full-screen client.

mod accounts;
mod api;
mod commands;
mod config;
mod error;
mod execution;
mod i18n;
mod login;
mod output;
mod read_state;
mod tui;

use crate::error::{Error, Result};
use clap::Parser;
use std::{
    io::{self, Write},
    process::ExitCode,
};
#[cfg(test)]
use {api::event::Event, config::Config, serde_json::Value};

#[derive(Parser)]
#[command(
    name = "nstr",
    version,
    about,
    after_help = "Search, author, note, thread and download need no account.\nTheir default relays are wss://relay.damus.io and wss://nos.lol;\ntext search uses wss://search.nos.today.\nRepeat --relay URL on these commands to override saved or default relays\n(1 to 16; wss://, or ws:// on localhost).\nAccount relays and publicKey come from config.json in NSTR_CONFIG_DIR when non-empty,\notherwise from nstr/config.json in the platform config directory.\nPosting additionally needs keyFile or a bunker URI.\nNSTR_PUBLIC_KEY, NSTR_RELAYS and NSTR_BUNKER stand in for the account\nin use, as publicKey, relays and bunker, without a config file.\nWithout a command, open the full-screen client; Esc at first login reads without an account.\nExit status: 0 success, 1 usage, 2 terminal, 3 local file, 4 network or relay, 5 unavailable."
)]
struct Cli {
    #[command(flatten)]
    output: terminal_kit::cli::OutputArgs,
    /// Use a saved account.
    #[arg(short, long, global = true)]
    account: Option<String>,
    #[arg(long = "relay", value_name = "URL",
        help = crate::login::localized(terminal_kit::n!("Override reading relays before or after search, author, note, thread or download, or for the full-screen client (repeat for 1 to 16 URLs).")))]
    relays: Vec<String>,
    #[command(subcommand)]
    command: Option<Command>,
}
// Global output flags remain accessible while their clap definition is shared.
impl std::ops::Deref for Cli {
    type Target = terminal_kit::cli::OutputArgs;

    fn deref(&self) -> &Self::Target {
        &self.output
    }
}

use commands::Command;

pub(crate) fn diagnostics(message: &str) {
    if writeln!(
        io::stderr().lock(),
        "{}",
        terminal_kit::text::drawable(message)
    )
    .is_err()
    {
        // The process exit code remains available when stderr is closed.
    }
}

fn run(cli: Cli) -> Result<()> {
    let (ctx, command) = execution::ExecutionContext::from_cli(cli)?;
    let Some(command) = command else {
        return tui::run(&ctx);
    };
    let (values, warnings) = commands::run(command, &ctx)?;
    for warning in warnings {
        diagnostics(&format!("warning: {warning}"));
    }
    let mut out = io::stdout().lock();
    for (i, value) in values.iter().enumerate() {
        if !output::emit(&mut out, value, ctx.json, i == 0)? {
            break;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let json_requested = std::env::args_os().any(|a| a == "--json");
    let result = match Cli::try_parse() {
        Ok(cli) => run(cli),
        Err(e)
            if matches!(
                e.kind(),
                clap::error::ErrorKind::DisplayHelp | clap::error::ErrorKind::DisplayVersion
            ) =>
        {
            match e.print() {
                Ok(()) => Ok(()),
                Err(e) if e.kind() == io::ErrorKind::BrokenPipe => Ok(()),
                Err(e) => Err(Error::file(e)),
            }
        }
        Err(e) => {
            let (message, help) = clap_usage(&e, std::env::args_os());
            let mut error = Error::usage(message);
            error.hint = Some(format!("run `{help}` for usage"));
            Err(error)
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            diagnostics(&e.to_string());
            if json_requested {
                match terminal_kit::output::write_json_line(
                    &mut io::stdout().lock(),
                    &terminal_kit::output::error_json(
                        &serde_json::Value::from(e.error.as_str()).to_string(),
                        e.hint
                            .as_deref()
                            .map(|hint| serde_json::Value::from(hint).to_string())
                            .as_deref(),
                        e.status,
                    ),
                ) {
                    Ok(_) => (),
                    Err(error) if error.kind() == io::ErrorKind::BrokenPipe => (),
                    Err(error) => diagnostics(
                        &Error::file(format!("cannot write output: {error}")).to_string(),
                    ),
                }
            }
            ExitCode::from(e.status)
        }
    }
}

// Partial parsing is used only for diagnostics when clap omits its usage line.
fn clap_usage(
    error: &clap::Error,
    args: impl IntoIterator<Item = impl Into<std::ffi::OsString> + Clone>,
) -> (String, String) {
    let path = terminal_kit::cli::command_path::<Cli>(args);
    let subcommands = path.iter().map(String::as_str);
    terminal_kit::output::usage_error(&error.to_string(), "nstr", subcommands)
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod usage_regressions {
    use super::*;

    #[test]
    fn clap_typo_preserves_search_suggestion() {
        let error = Cli::try_parse_from(["nstr", "serch"]).err().unwrap();
        let message = clap_usage(&error, ["nstr", "serch"]).0;
        assert!(message.contains("search"), "{message}");
    }

    #[test]
    fn missing_search_query_uses_subcommand_help() {
        let error = Cli::try_parse_from(["nstr", "search"]).err().unwrap();
        let (_, help) = clap_usage(&error, ["nstr", "search"]);
        assert_eq!(help, "nstr search --help");
    }
}

#[cfg(test)]
mod invalid_value_regressions {
    use super::*;

    #[test]
    fn invalid_search_limit_uses_subcommand_help() {
        let error = Cli::try_parse_from(["nstr", "search", "cats", "-n", "invalid"])
            .err()
            .unwrap();
        let (_, help) = clap_usage(&error, ["nstr", "search", "cats", "-n", "invalid"]);
        assert_eq!(help, "nstr search --help");
    }
}

#[cfg(test)]
mod execution_tests;
