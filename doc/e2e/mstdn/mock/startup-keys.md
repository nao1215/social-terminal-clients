# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn startup keys](#mstdn-startup-keys): 1 scenario
  - [help typed immediately at startup opens the help screen](#scenario-help-typed-immediately-at-startup-opens-the-help-screen)

## mstdn startup keys
Source: `crates/mastodon-terminal-client/e2e/atago/startup-keys.atago.yaml`
### Scenario: help typed immediately at startup opens the help screen
_skipped on Windows_
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service": "${api.url}", "userId": "7", "username": "me", "token": "fake-startup-token", "scopes": ["read"]}
```

_Fixture `cfg/accounts.json`:_

```text
{"current": "127.0.0.1:${api.port}"}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
