# atago Behavior Specs
## Summary
1 suite · 3 scenarios
## Contents
- [bsky usage guidance](#bsky-usage-guidance): 3 scenarios
  - [missing search query points to subcommand help](#scenario-missing-search-query-points-to-subcommand-help)
  - [mistyped search suggests the closest subcommand](#scenario-mistyped-search-suggests-the-closest-subcommand)
  - [invalid search option value points to subcommand help](#scenario-invalid-search-option-value-points-to-subcommand-help)

## bsky usage guidance
Source: `crates/bluesky-terminal-client/e2e/atago/usage.atago.yaml`
### Scenario: missing search query points to subcommand help
#### Given
- Environment variables are set: BSKY_CONFIG_DIR, LC_ALL.

#### When

```shell
bsky search --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `bsky search --help` for usage ``
- stderr contains `` run `bsky search --help` for usage ``

### Scenario: mistyped search suggests the closest subcommand
#### Given
- Environment variables are set: BSKY_CONFIG_DIR, LC_ALL.

#### When

```shell
bsky serch --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.error` matches `/similar subcommand.*search/`
- stderr contains `search`

### Scenario: invalid search option value points to subcommand help
#### Given
- Environment variables are set: BSKY_CONFIG_DIR, LC_ALL.

#### When

```shell
bsky search cats -n invalid --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `bsky search --help` for usage ``
