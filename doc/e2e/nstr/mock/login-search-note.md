# atago Behavior Specs
## Summary
1 suite · 4 scenarios
## Contents
- [nstr login and author contracts](#nstr-login-and-author-contracts): 4 scenarios
  - [contract first login searches without editing saved configuration](#scenario-contract-first-login-searches-without-editing-saved-configuration)
  - [contract note and thread show the same nonnull author in JSON and text](#scenario-contract-note-and-thread-show-the-same-nonnull-author-in-json-and-text)
  - [contract CLI prompt accepts optional search relays and searches immediately](#scenario-contract-cli-prompt-accepts-optional-search-relays-and-searches-immediately)
  - [contract full-screen optional search relays are saved for the next command](#scenario-contract-full-screen-optional-search-relays-are-saved-for-the-next-command)

## nstr login and author contracts
Source: `crates/nostr-terminal-client/e2e/atago/login-search-note.atago.yaml`
### Scenario: contract first login searches without editing saved configuration
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity --no-key`.
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr login reader --public-key 76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742 --relay ${relay}
nstr search carol --json
```

#### Then
- after `nstr login reader --public-key 76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742 --relay ${relay}`:
  - exit code is `0`
- after `nstr search carol --json`:
  - exit code is `0`
  - stdout at `$.text` equals `carol is not followed`
  - file `login/accounts/reader.json` at `$.searchRelays[0]` equals `${relay}`

### Scenario: contract note and thread show the same nonnull author in JSON and text
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --no-key`.
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_note_author.py"
```

#### Then
- exit code is `0`

### Scenario: contract CLI prompt accepts optional search relays and searches immediately
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr login reader --public-key 76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742 --relay ${relay} --json
nstr search carol --json
```

#### Then
- after `interactive (pty): nstr login reader --public-key 76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742 --relay ${relay} --json`:
  - exit code is `0`
- after `nstr search carol --json`:
  - exit code is `0`
  - stdout at `$.text` equals `carol is not followed`

### Scenario: contract full-screen optional search relays are saved for the next command
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
nstr search carol --json
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `nstr search carol --json`:
  - exit code is `0`
  - stdout at `$.text` equals `carol is not followed`
