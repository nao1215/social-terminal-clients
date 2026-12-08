# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr startup keys](#nstr-startup-keys): 1 scenario
  - [help typed immediately at startup opens the help screen](#scenario-help-typed-immediately-at-startup-opens-the-help-screen)

## nstr startup keys
Source: `crates/nostr-terminal-client/e2e/atago/startup-keys.atago.yaml`
### Scenario: help typed immediately at startup opens the help screen
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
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
