# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr mouse](#nstr-mouse): 1 scenario
  - [mouse wheel tabs post selection activation and saved capture toggle](#scenario-mouse-wheel-tabs-post-selection-activation-and-saved-capture-toggle)

## nstr mouse
Source: `crates/nostr-terminal-client/e2e/atago/mouse.atago.yaml`
### Scenario: mouse wheel tabs post selection activation and saved capture toggle
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --no-key`.
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `cfg/settings.json` contains `"mouse": true`
