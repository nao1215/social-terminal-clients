//! Shared command-line argument groups. Protocol options stay in the clients.

use clap::Args;
use std::{num::NonZeroUsize, path::PathBuf};

/// A client's existing count parser, including its diagnostic and whitespace policy.
pub trait LimitValue: Clone + Send + Sync + 'static {
    /// Parse a strictly positive count.
    fn parse(value: &str) -> Result<Self, String>;
    /// Existing help for this representation, if it has one.
    const HELP: Option<&'static str>;
}

impl LimitValue for usize {
    fn parse(value: &str) -> Result<Self, String> {
        match value.trim().parse::<usize>() {
            Ok(0) => Err("it is how many to list, so 1 or more".into()),
            Ok(n) => Ok(n),
            Err(_) => Err("it is how many to list, a whole number of 1 or more".into()),
        }
    }
    const HELP: Option<&'static str> = None;
}

impl LimitValue for NonZeroUsize {
    fn parse(value: &str) -> Result<Self, String> {
        value.parse::<Self>().map_err(|error| error.to_string())
    }
    const HELP: Option<&'static str> = Some("Maximum results (at least one)");
}

/// Read count; clients explicitly retain their count type and default.
#[derive(Debug, Args)]
pub struct LimitArgs<T: LimitValue = usize, const DEFAULT: usize = 20> {
    /// The strictly positive number of results requested.
    #[arg(short = 'n', long, default_value = DEFAULT.to_string(), value_parser = T::parse, help = T::HELP)]
    pub limit: T,
}

/// Destination shared by downloads and bulk author exports.
#[derive(Debug, Args)]
pub struct DownloadOutputArgs {
    /// The folder to save in instead of the download folder.
    #[arg(short = 'o', long, value_name = "DIR")]
    pub output: Option<PathBuf>,
}

/// Download destination and optional metadata sidecar.
#[derive(Debug, Args)]
pub struct DownloadArgs {
    /// Destination; omitted to use the client's download folder.
    #[command(flatten)]
    pub directory: DownloadOutputArgs,
    /// Write post metadata beside downloaded files.
    #[arg(long)]
    pub info: bool,
}

/// Global output selection supported by every client.
#[derive(Debug, Args)]
pub struct OutputArgs {
    /// Print JSON lines in the shared client format, including errors.
    #[arg(long, global = true)]
    pub json: bool,
}

/// The parsed subcommand path, retaining partial matches when arguments are invalid.
pub fn command_path<C: clap::CommandFactory>(
    args: impl IntoIterator<Item = impl Into<std::ffi::OsString> + Clone>,
) -> Vec<String> {
    let matches = C::command()
        .ignore_errors(true)
        .try_get_matches_from(args)
        .unwrap_or_default();
    std::iter::successors(matches.subcommand(), |(_, m)| m.subcommand())
        .map(|(name, _)| name.to_string())
        .collect()
}

/// What to say when the environment holds only part of a login: `set`
/// names the variables that hold a value, `missing` those the login still
/// needs. None when either list is empty: the environment then gives no
/// login or a whole one. The caller uses the saved login instead, so a
/// variable set for another program does not stop a command that runs on
/// it. The warning names variables and never shows values, since one may
/// be a password.
pub fn partial_env_warning(set: &[&str], missing: &[&str]) -> Option<String> {
    fn names(list: &[&str]) -> String {
        match list {
            [] => String::new(),
            [one] => (*one).to_string(),
            [init @ .., last] => format!("{} and {last}", init.join(", ")),
        }
    }
    if set.is_empty() || missing.is_empty() {
        return None;
    }
    let be = |list: &[&str]| if list.len() == 1 { "is" } else { "are" };
    Some(format!(
        "{} {} not set, so {} {} ignored",
        names(missing),
        be(missing),
        names(set),
        be(set)
    ))
}

#[cfg(test)]
mod tests {
    use rstest::rstest;

    #[rstest]
    #[case(&["A"], &["B"], Some("B is not set, so A is ignored"))]
    #[case(&["C"], &["A", "B"], Some("A and B are not set, so C is ignored"))]
    #[case(&["A", "C"], &["B"], Some("B is not set, so A and C are ignored"))]
    #[case(&["A", "B", "C"], &["D"], Some("D is not set, so A, B and C are ignored"))]
    #[case(&[], &["A", "B"], None)]
    #[case(&["A", "B"], &[], None)]
    fn a_partial_login_in_the_environment_names_what_is_missing(
        #[case] set: &[&str],
        #[case] missing: &[&str],
        #[case] expected: Option<&str>,
    ) {
        assert_eq!(partial_env_warning(set, missing).as_deref(), expected);
    }

    use super::*;
    use clap::Parser;
    use std::num::NonZeroUsize;

    #[derive(Debug, Parser)]
    struct Read {
        #[command(flatten)]
        limit: LimitArgs,
    }

    #[derive(Debug, Parser)]
    struct Relationships {
        #[command(flatten)]
        limit: LimitArgs<usize, 50>,
    }

    #[derive(Debug, Parser)]
    struct RelayRead {
        #[command(flatten)]
        limit: LimitArgs<NonZeroUsize>,
    }

    #[test]
    fn limit_defaults_and_explicit_client_parameters() {
        assert_eq!(Read::parse_from(["read"]).limit.limit, 20);
        assert_eq!(Relationships::parse_from(["read"]).limit.limit, 50);
        assert_eq!(RelayRead::parse_from(["read"]).limit.limit.get(), 20);
        assert_eq!(Read::parse_from(["read", "-n", " 2 "]).limit.limit, 2);
        assert!(RelayRead::try_parse_from(["read", "-n", " 2 "]).is_err());
    }

    #[test]
    fn limits_reject_zero_negative_overflow_and_non_numbers() {
        for bad in ["0", "-1", "1.5", "no", "18446744073709551616"] {
            assert!(
                Read::try_parse_from(["read", "--limit", bad]).is_err(),
                "{bad}"
            );
            assert!(
                RelayRead::try_parse_from(["read", "--limit", bad]).is_err(),
                "{bad}"
            );
        }
        for good in ["1".to_string(), usize::MAX.to_string()] {
            assert!(Read::try_parse_from(["read", "-n", &good]).is_ok());
            assert!(RelayRead::try_parse_from(["read", "-n", &good]).is_ok());
        }
    }

    #[derive(Debug, Parser)]
    struct Download {
        #[command(flatten)]
        files: DownloadArgs,
    }

    #[test]
    fn download_info_with_and_without_a_directory() {
        let defaults = Download::parse_from(["download"]).files;
        assert!(defaults.directory.output.is_none());
        assert!(!defaults.info);
        for flag in ["-o", "--output"] {
            let files = Download::parse_from(["download", flag, "archive", "--info"]).files;
            assert_eq!(
                files.directory.output.unwrap(),
                std::path::PathBuf::from("archive")
            );
            assert!(files.info);
        }
        let files = Download::parse_from(["download", "--info"]).files;
        assert!(files.info);
        assert!(files.directory.output.is_none());
    }

    #[derive(Debug, Parser)]
    struct Selection {
        #[command(flatten)]
        output: OutputArgs,
    }

    #[test]
    fn output_selection_defaults_to_text_and_accepts_json() {
        assert!(!Selection::parse_from(["read"]).output.json);
        assert!(Selection::parse_from(["read", "--json"]).output.json);
        assert!(Selection::try_parse_from(["read", "--raw"]).is_err());
    }
}

#[cfg(test)]
mod path_tests {
    use super::*;
    use clap::{Parser, Subcommand};

    #[derive(Parser)]
    struct Client {
        #[command(flatten)]
        output: OutputArgs,
        #[command(subcommand)]
        command: Option<Command>,
    }

    #[derive(Subcommand)]
    enum Command {
        Search {
            query: String,
            #[command(flatten)]
            limit: LimitArgs,
        },
    }

    #[test]
    fn partial_parsing_retains_the_command_with_bad_or_missing_values() {
        for args in [
            vec!["client", "search"],
            vec!["client", "search", "cats", "-n", "bad"],
            vec!["client", "--json", "search", "cats", "--unknown"],
        ] {
            assert_eq!(command_path::<Client>(args), ["search"]);
        }
        assert!(command_path::<Client>(["client", "serch"]).is_empty());
    }
}
