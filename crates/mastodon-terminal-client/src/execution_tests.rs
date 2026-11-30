use super::*;

#[test]
fn invalid_host_is_rejected_before_either_execution_path() {
    for command in [None, Some("accounts")] {
        let mut args = vec!["client", "--host", "ftp://localhost", "--json"];
        args.extend(command);
        let cli = Cli::try_parse_from(args).unwrap();
        assert!(cli.json);
        // Explicit invalid hosts are rejected before account files are read or a
        // terminal/network connection is opened, including the full-screen path.
        let error = run(cli).unwrap_err();
        assert_eq!(error.kind(), Kind::Usage);
        assert!(error.message().contains("invalid host"), "{error}");
    }
}
