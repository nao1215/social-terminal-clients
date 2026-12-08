# atago Behavior Specs
## Summary
1 suite · 4 scenarios
## Contents
- [msky usage guidance](#msky-usage-guidance): 4 scenarios
  - [missing search query points to subcommand help](#scenario-missing-search-query-points-to-subcommand-help)
  - [mistyped search suggests the closest subcommand](#scenario-mistyped-search-suggests-the-closest-subcommand)
  - [invalid search option value points to subcommand help](#scenario-invalid-search-option-value-points-to-subcommand-help)
  - [a Japanese locale shows the help and search errors in Japanese](#scenario-a-japanese-locale-shows-the-help-and-search-errors-in-japanese)

## msky usage guidance
Source: `crates/misskey-terminal-client/e2e/atago/usage.atago.yaml`
### Scenario: missing search query points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `msky search --help` for usage ``
- stderr contains `` run `msky search --help` for usage ``

### Scenario: mistyped search suggests the closest subcommand
#### Given
- Environment variables are set: LC_ALL, MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky serch --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.error` matches `/similar subcommand.*search/`
- stderr contains `search`

### Scenario: invalid search option value points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search cats -n invalid --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `msky search --help` for usage ``

### Scenario: a Japanese locale shows the help and search errors in Japanese
#### Given
- Environment variables are set: LC_ALL, MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky download --help
msky search cats --accounts --cursor abc --json
```

#### Then
- after `msky download --help`:
  - exit code is `0`
  - stdout contains `ダウンロードしたファイルと同じ場所に投稿情報を保存します。`
- after `msky search cats --accounts --cursor abc --json`:
  - exit code is `1`
  - stdout at `$.status` equals `1`; at `$.error` equals `` --accounts の --cursor には `next:` が示した位置（数値）を指定します。abc は使えません ``
