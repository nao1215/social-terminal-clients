# atago Behavior Specs
## Summary
1 suite · 11 scenarios
## Contents
- [nstr parity screens](#nstr-parity-screens): 11 scenarios
  - [warnings profiles search columns actions and declined confirmations](#scenario-warnings-profiles-search-columns-actions-and-declined-confirmations)
  - [first run Escape opens a Japanese visitor view without creating an account](#scenario-first-run-escape-opens-a-japanese-visitor-view-without-creating-an-account)
  - [profile form and private message writes reach only local services](#scenario-profile-form-and-private-message-writes-reach-only-local-services)
  - [first page fetches mutes concurrently and never draws muted authors](#scenario-first-page-fetches-mutes-concurrently-and-never-draws-muted-authors)
  - [invalid settings JSON warns and keeps the original file](#scenario-invalid-settings-json-warns-and-keeps-the-original-file)
  - [D publishes delete only after confirmation or send](#scenario-d-publishes-delete-only-after-confirmation-or-send)
  - [f publishes contacts only after confirmation or send](#scenario-f-publishes-contacts-only-after-confirmation-or-send)
  - [B publishes mute only after confirmation or send](#scenario-b-publishes-mute-only-after-confirmation-or-send)
  - [! publishes report only after confirmation or send](#scenario--publishes-report-only-after-confirmation-or-send)
  - [Q publishes quote only after confirmation or send](#scenario-q-publishes-quote-only-after-confirmation-or-send)
  - [H L and arrow focus plus both reorder keys persist account column order](#scenario-h-l-and-arrow-focus-plus-both-reorder-keys-persist-account-column-order)

## nstr parity screens
Source: `crates/nostr-terminal-client/e2e/atago/parity-tui.atago.yaml`
### Scenario: warnings profiles search columns actions and declined confirmations
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" none
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" none`:
  - exit code is `0`
  - stdout contains `checked none`

### Scenario: first run Escape opens a Japanese visitor view without creating an account
#### Given
- The command runs with a cleared environment (passing through: PATH, HOME, USERPROFILE, APPDATA, LOCALAPPDATA).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `empty/config.json` does not exist

### Scenario: profile form and private message writes reach only local services
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_dm.py"
python3 "${specdir}/testdata/check_tui.py" profile-chat
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_dm.py"`:
  - exit code is `0`
  - stdout contains `gift wraps verified independently`
- after `python3 "${specdir}/testdata/check_tui.py" profile-chat`:
  - exit code is `0`

### Scenario: first page fetches mutes concurrently and never draws muted authors
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --overlap-mute`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`

### Scenario: invalid settings JSON warns and keeps the original file
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{invalid json
```

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `cfg/settings.json` equals exact bytes

### Scenario: D publishes delete only after confirmation or send
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" delete
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" delete`:
  - exit code is `0`

### Scenario: f publishes contacts only after confirmation or send
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" contacts
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" contacts`:
  - exit code is `0`

### Scenario: B publishes mute only after confirmation or send
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" mute
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" mute`:
  - exit code is `0`

### Scenario: ! publishes report only after confirmation or send
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" report
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" report`:
  - exit code is `0`

### Scenario: Q publishes quote only after confirmation or send
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" quote
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" quote`:
  - exit code is `0`

### Scenario: H L and arrow focus plus both reorder keys persist account column order
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 -c "import json; from pathlib import Path; p=json.loads(Path('cfg/config.json').read_text())['publicKey']; Path('cfg/state-'+p+'.json').write_text(json.dumps({'columns':['home','notifications','search:bob']}))"
# capture ${public} from file cfg/config.json
# interactive (pty): nstr
```

#### Then
- after `python3 -c "import json; from pathlib import Path; p=json.loads(Path('cfg/config.json').read_text())['publicKey']; Path('cfg/state-'+p+'.json').write_text(json.dumps({'columns':['home','notifications','search:bob']}))"`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
  - file `cfg/state-${public}.json` at `$.columns` equals `[home search:bob notifications]`
