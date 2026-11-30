use super::*;
use crate::execution::ExecutionContext;

#[test]
fn visitor_output_and_service_reach_both_execution_paths() {
    let dir = tempfile::tempdir().unwrap();
    let accounts = AccountStore::open(dir.path());
    for command in [None, Some("accounts")] {
        let mut args = vec!["bsky", "--service", "http://localhost:8080", "--raw"];
        args.extend(command);
        let cli = Cli::try_parse_from(args).unwrap();
        let service = api::normalize_service(&cli.service).unwrap();
        let ctx = ExecutionContext::new(&cli, dir.path(), &accounts, &service).unwrap();
        assert!(ctx.session.is_none());
        assert!(ctx.json);
        assert!(ctx.raw);
        assert_eq!(ctx.service, service);
        assert_eq!(ctx.lang, i18n::current());
    }
}
