# atago Behavior Specs
## Summary
1 suite · 4 scenarios
## Contents
- [nstr whoami](#nstr-whoami): 4 scenarios
  - [whoami prints the newest profile metadata](#scenario-whoami-prints-the-newest-profile-metadata)
  - [terminal errors are exit 2, usage errors exit 1, and config errors exit 3](#scenario-terminal-errors-are-exit-2-usage-errors-exit-1-and-config-errors-exit-3)
  - [the public key and relays from the environment read without a config file](#scenario-the-public-key-and-relays-from-the-environment-read-without-a-config-file)
  - [part of the account in the environment leaves the saved account in use, with a warning](#scenario-part-of-the-account-in-the-environment-leaves-the-saved-account-in-use-with-a-warning)

## nstr whoami
Source: `crates/nostr-terminal-client/e2e/atago/whoami.atago.yaml`
### Scenario: whoami prints the newest profile metadata
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --dead`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr whoami
nstr whoami --json
```

#### Then
- after `nstr whoami`:
  - exit code is `0`
  - stdout equals an exact value
  - stderr contains `warning: ws://127.0.0.1:`, does not contain `${relay}`
- after `nstr whoami --json`:
  - exit code is `0`
  - stdout at `$.id` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`; at `$.username` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`; at `$.npub` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`; at `$.nprofile` equals `nprofile1qqs8d3gpyqv2m4plf4dnsshy0828s5pn8e9cv5jeg6rzga65dmkhwssm2jru0`; at `$.name` equals `Alice 🐈‍⬛`; at `$.description` equals `テスト用のアカウントです`; at `$.picture` equals `http://127.0.0.1:9/alice.png`; at `$.host` equals `null`; at `$.url` equals `null`; at `$.followersCount` equals `null`
  - file `requests.jsonl` contains `["REQ", "nstr-0", {"authors": ["76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742"], "kinds": [0], "limit": 1}]`

#### Expected output
_expected stdout:_

```text
npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8
Alice 🐈‍⬛
テスト用のアカウントです
```

### Scenario: terminal errors are exit 2, usage errors exit 1, and config errors exit 3
#### Given
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Fixture file `unselected/accounts/reader.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Fixture file `bad/config.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Fixture file `http/config.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `unselected/accounts/reader.json`:_

```text
{"publicKey": "76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742", "relays": ["ws://127.0.0.1:1/"]}
```

_Fixture `bad/config.json`:_

```text
{"publicKey": "npub1notakey", "relays": ["ws://127.0.0.1:1/"]}
```

_Fixture `http/config.json`:_

```text
{"publicKey": "76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742", "relays": ["https://127.0.0.1:1/"]}
```

#### When

```shell
nstr --json
nstr timeline -n 0
nstr notifications -n x --json
nstr post "  "
nstr whoami --json
nstr search "#nostr"
nstr timeline
nstr notifications
```

#### Then
- after `nstr --json`:
  - exit code is `2`
  - stdout at `$.error` equals `nstr needs an interactive terminal`; at `$.status` equals `2`
  - stderr contains `error: nstr needs an interactive terminal`
- after `nstr timeline -n 0`:
  - exit code is `1`
  - stderr contains `error: invalid value '0' for '--limit <LIMIT>'`
- after `nstr notifications -n x --json`:
  - exit code is `1`
  - stdout at `$.status` equals `1`
- after `nstr post "  "`:
  - exit code is `1`
  - stderr equals an exact value
- after `nstr whoami --json`:
  - exit code is `3`
  - stdout at `$.status` equals `3`; at `$.hint` equals `` no account is saved; run `nstr login` first ``
  - stderr contains `error: cannot open config `
- after `nstr search "#nostr"`:
  - exit code is `3`
  - stderr contains `` hint: choose an account with `nstr accounts --use NAME` ``
- after `nstr timeline`:
  - exit code is `3`
  - stderr equals an exact value
- after `nstr notifications`:
  - exit code is `3`
  - stderr equals an exact value

#### Expected output
_expected stderr:_

```text
error: post text must not be empty
hint: run `nstr --help` for usage
```

_expected stderr:_

```text
error: publicKey must be hex, npub or nprofile
```

_expected stderr:_

```text
error: relay URLs require ws:// or wss://, a host, no credentials and no fragment
```

### Scenario: the public key and relays from the environment read without a config file
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, NSTR_PUBLIC_KEY, NSTR_RELAYS, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, NSTR_PUBLIC_KEY, NSTR_RELAYS, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, NSTR_PUBLIC_KEY, NSTR_RELAYS, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 -c "import os; os.mkdir('ci')"
nstr whoami --json
nstr author npub1yluhcpenal4x57hawx40489ppxpfsgn5emgnahx6ce09kcetkkysac2sl5 -n 2 --json
nstr post --dry-run --json "CI から 🐈‍⬛"
```

#### Then
- after `nstr whoami --json`:
  - exit code is `0`
  - stdout at `$.id` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`; at `$.username` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`; at `$.host` equals `null`; at `$.name` equals `Alice 🐈‍⬛`
  - stderr is empty
- after `nstr author npub1yluhcpenal4x57hawx40489ppxpfsgn5emgnahx6ce09kcetkkysac2sl5 -n 2 --json`:
  - exit code is `0`
  - stdout matches `/^\{[^\n]*"text":"返信です"[^\n]*\}\n\{[^\n]*"text":"bob の二つ目 👨‍👩‍👧"[^\n]*\}\n$/`
  - stderr matches `/^next: --cursor 1767225900:[0-9a-f]{64}\n$/`
- after `nstr post --dry-run --json "CI から 🐈‍⬛"`:
  - exit code is `0`
  - stdout at `$.dryRun` equals `true`; at `$.username` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`; at `$.host` equals `null`; at `$.relays` equals `[${relay}]`; at `$.post.text` equals `CI から 🐈‍⬛`
  - stderr is empty
  - dir `ci` has 0 entries

### Scenario: part of the account in the environment leaves the saved account in use, with a warning
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: NSTR_BUNKER, NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_BUNKER, NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_BUNKER, NSTR_CONFIG_DIR, NSTR_PUBLIC_KEY.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr whoami
nstr whoami --json
nstr whoami --json
```

#### Then
- after `nstr whoami`:
  - exit code is `0`
  - stdout equals an exact value
  - stderr equals an exact value
- after `nstr whoami --json`:
  - exit code is `0`
  - stdout at `$.id` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`; at `$.name` equals `Alice 🐈‍⬛`
  - stderr equals an exact value
  - stdout does not contain `e2e-bunker-word`, `bunker://`, `warning:`
  - stderr does not contain `e2e-bunker-word`, `bunker://`
- after `nstr whoami --json`:
  - exit code is `3`
  - stdout at `$.status` equals `3`; at `$.hint` equals `` no account is saved; run `nstr login` first ``
  - stderr matches `/^warning: NSTR_RELAYS is not set, so NSTR_PUBLIC_KEY and NSTR_BUNKER are ignored\nerror: cannot open config /`
  - stderr does not contain `e2e-bunker-word`, `bunker://`

#### Expected output
_expected stdout:_

```text
npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8
Alice 🐈‍⬛
テスト用のアカウントです
```

_expected stderr:_

```text
warning: NSTR_PUBLIC_KEY and NSTR_RELAYS are not set, so NSTR_BUNKER is ignored
```

_expected stderr:_

```text
warning: NSTR_PUBLIC_KEY and NSTR_RELAYS are not set, so NSTR_BUNKER is ignored
```

