# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn Japanese shared help](#mstdn-japanese-shared-help): 1 scenario
  - [Japanese shared help text](#scenario-japanese-shared-help-text)

## mstdn Japanese shared help
Source: `crates/mastodon-terminal-client/e2e/atago/help-i18n.atago.yaml`
### Scenario: Japanese shared help text
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with a cleared environment (passing through: PATH, HOME, USERPROFILE, APPDATA, LOCALAPPDATA).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service":"${api.url}","userId":"me","username":"me","token":"test","scopes":["read","write"]}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
