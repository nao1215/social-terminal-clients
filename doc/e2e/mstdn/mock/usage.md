# atago Behavior Specs
## Summary
1 suite · 4 scenarios
## Contents
- [mstdn usage guidance](#mstdn-usage-guidance): 4 scenarios
  - [missing search query points to subcommand help](#scenario-missing-search-query-points-to-subcommand-help)
  - [mistyped search suggests the closest subcommand](#scenario-mistyped-search-suggests-the-closest-subcommand)
  - [saving files documentation includes the implemented author prefix](#scenario-saving-files-documentation-includes-the-implemented-author-prefix)
  - [invalid search option value points to subcommand help](#scenario-invalid-search-option-value-points-to-subcommand-help)

## mstdn usage guidance
Source: `crates/mastodon-terminal-client/e2e/atago/usage.atago.yaml`
### Scenario: missing search query points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
mstdn search --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `mstdn search --help` for usage ``
- stderr contains `` run `mstdn search --help` for usage ``

### Scenario: mistyped search suggests the closest subcommand
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
mstdn serch --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.error` matches `/similar subcommand.*search/`
- stderr contains `search`

### Scenario: saving files documentation includes the implemented author prefix
#### Given
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
python3 -c "from pathlib import Path; text=Path(r'${specdir}', '..', '..', 'README.md').read_text(encoding='utf-8'); assert '<author>-<post id>-<n>.<ext>' in text"
```

#### Then
- exit code is `0`

### Scenario: invalid search option value points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
mstdn search cats -n invalid --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `mstdn search --help` for usage ``
