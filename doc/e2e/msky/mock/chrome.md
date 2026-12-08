# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [msky narrow screen chrome](#msky-narrow-screen-chrome): 1 scenario
  - [complete composer hints and picture capability in help at 80 columns](#scenario-complete-composer-hints-and-picture-capability-in-help-at-80-columns)

## msky narrow screen chrome
Source: `crates/misskey-terminal-client/e2e/atago/chrome.atago.yaml`
### Scenario: complete composer hints and picture capability in help at 80 columns
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service":"${api.url}","userId":"me","username":"me","token":"test","permissions":["read:account","write:notes","write:drive"]}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

#### When

```shell
# interactive (pty): msky
```

#### Then
- exit code is `0`
