# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr Japanese shared help](#nstr-japanese-shared-help): 1 scenario
  - [Japanese shared help text](#scenario-japanese-shared-help-text)

## nstr Japanese shared help
Source: `crates/nostr-terminal-client/e2e/atago/help-i18n.atago.yaml`
### Scenario: Japanese shared help text
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with a cleared environment (passing through: PATH, HOME, USERPROFILE, APPDATA, LOCALAPPDATA).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
