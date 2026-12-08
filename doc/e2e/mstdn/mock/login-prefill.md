# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [mstdn login prefill](#mstdn-login-prefill): 2 scenarios
  - [login preselects the host from flag](#scenario-login-preselects-the-host-from-flag)
  - [login preselects the host from environment](#scenario-login-preselects-the-host-from-environment)

## mstdn login prefill
Source: `crates/mastodon-terminal-client/e2e/atago/login-prefill.atago.yaml`
### Scenario: login preselects the host from flag
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): mstdn --host ${api.url}
```

#### Then
- exit code is `0`
- mock `api` received `/api/v1/apps` exactly 1 time(s)

### Scenario: login preselects the host from environment
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
- mock `api` received `/api/v1/apps` exactly 1 time(s)
