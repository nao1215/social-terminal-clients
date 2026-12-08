# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn mouse](#mstdn-mouse): 1 scenario
  - [mouse wheel tabs post selection activation and saved capture toggle](#scenario-mouse-wheel-tabs-post-selection-activation-and-saved-capture-toggle)

## mstdn mouse
Source: `crates/mastodon-terminal-client/e2e/atago/mouse.atago.yaml`
### Scenario: mouse wheel tabs post selection activation and saved capture toggle
_skipped on Windows_
#### Given
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service": "${api.url}", "userId": "me", "username": "me", "token": "fake"}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

_Fixture `cfg/settings.json`:_

```text
{"check_new_posts":false}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
- file `cfg/settings.json` contains `"mouse": true`
