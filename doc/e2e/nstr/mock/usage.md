# atago Behavior Specs
## Summary
1 suite · 3 scenarios
## Contents
- [nstr usage guidance](#nstr-usage-guidance): 3 scenarios
  - [missing search query points to subcommand help](#scenario-missing-search-query-points-to-subcommand-help)
  - [mistyped search suggests the closest subcommand](#scenario-mistyped-search-suggests-the-closest-subcommand)
  - [invalid search option value points to subcommand help](#scenario-invalid-search-option-value-points-to-subcommand-help)

## nstr usage guidance
Source: `crates/nostr-terminal-client/e2e/atago/usage.atago.yaml`
### Scenario: missing search query points to subcommand help
#### Given
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr search --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `nstr search --help` for usage ``
- stderr contains `` run `nstr search --help` for usage ``

### Scenario: mistyped search suggests the closest subcommand
#### Given
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr serch --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.error` matches `/similar subcommand.*search/`
- stderr contains `search`

### Scenario: invalid search option value points to subcommand help
#### Given
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr search cats -n invalid --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `nstr search --help` for usage ``
