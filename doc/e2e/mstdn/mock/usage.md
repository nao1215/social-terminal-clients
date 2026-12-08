# atago Behavior Specs
## Summary
1 suite · 5 scenarios
## Contents
- [mstdn usage guidance](#mstdn-usage-guidance): 5 scenarios
  - [missing search query points to subcommand help](#scenario-missing-search-query-points-to-subcommand-help)
  - [mistyped search suggests the closest subcommand](#scenario-mistyped-search-suggests-the-closest-subcommand)
  - [saving files documentation includes the implemented author prefix](#scenario-saving-files-documentation-includes-the-implemented-author-prefix)
  - [invalid search option value points to subcommand help](#scenario-invalid-search-option-value-points-to-subcommand-help)
  - [a Japanese locale shows the search errors in Japanese](#scenario-a-japanese-locale-shows-the-search-errors-in-japanese)

## mstdn usage guidance
Source: `crates/mastodon-terminal-client/e2e/atago/usage.atago.yaml`
### Scenario: missing search query points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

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
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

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
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 -c "from pathlib import Path; text=Path(r'${specdir}', '..', '..', 'README.md').read_text(encoding='utf-8'); assert '<author>-<post id>-<n>.<ext>' in text"
```

#### Then
- exit code is `0`

### Scenario: invalid search option value points to subcommand help
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn search cats -n invalid --json
```

#### Then
- exit code is `1`
- stdout at `$.status` equals `1`; at `$.hint` equals `` run `mstdn search --help` for usage ``

### Scenario: a Japanese locale shows the search errors in Japanese
#### Given
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn search cats --json
mstdn search cats --accounts --cursor abc --json
```

#### Then
- after `mstdn search cats --json`:
  - exit code is `1`
  - stdout at `$.status` equals `1`; at `$.error` equals `mastodon.social は、ログインしたアカウントにだけ投稿の本文検索を許しています`; at `$.hint` matches `` /^`mstdn login --host mastodon.social` を実行するか/ ``
- after `mstdn search cats --accounts --cursor abc --json`:
  - exit code is `1`
  - stdout at `$.status` equals `1`; at `$.error` equals `文字やアカウントの検索の --cursor は読み飛ばす件数（数値）です。"abc" は使えません`
