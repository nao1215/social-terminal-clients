use super::*;
use crate::execution::ExecutionContext;

#[test]
fn relay_account_and_output_survive_execution_context() {
    for args in [
        vec![
            "nstr",
            "-a",
            "local",
            "--json",
            "--relay",
            "ws://localhost:8080",
        ],
        vec![
            "nstr",
            "-a",
            "local",
            "--json",
            "--relay",
            "ws://localhost:8080",
            "search",
            "test",
        ],
        vec![
            "nstr",
            "-a",
            "local",
            "--json",
            "search",
            "test",
            "--relay",
            "ws://localhost:8080",
        ],
    ] {
        let (ctx, _) = ExecutionContext::from_cli(Cli::try_parse_from(args).unwrap()).unwrap();
        assert_eq!(ctx.account.as_deref(), Some("local"));
        assert!(ctx.json);
        assert_eq!(ctx.relays, ["ws://localhost:8080"]);
        assert_eq!(ctx.lang, login::locale_lang());
    }
}

#[test]
fn unsupported_top_level_relay_still_fails_before_execution() {
    let cli = Cli::try_parse_from(["nstr", "--relay", "ws://localhost:8080", "accounts"]).unwrap();
    assert!(ExecutionContext::from_cli(cli).is_err());
}
