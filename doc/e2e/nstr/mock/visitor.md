# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr visitor](#nstr-visitor): 1 scenario
  - [Escape reads as a visitor and account tabs explain login](#scenario-escape-reads-as-a-visitor-and-account-tabs-explain-login)

## nstr visitor
Source: `crates/nostr-terminal-client/e2e/atago/visitor.atago.yaml`
### Scenario: Escape reads as a visitor and account tabs explain login
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr --relay ${relay}
python3 "${specdir}/testdata/check_tui.py" visitor
```

#### Then
- after `interactive (pty): nstr --relay ${relay}`:
  - exit code is `0`
  - file `published.json` does not exist
- after `python3 "${specdir}/testdata/check_tui.py" visitor`:
  - exit code is `0`
  - file `empty/config.json` does not exist
