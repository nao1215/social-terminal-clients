# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [msky explicit login host](#msky-explicit-login-host): 2 scenarios
  - [the explicit host is selected and skips the directory](#scenario-the-explicit-host-is-selected-and-skips-the-directory)
  - [MSKY_HOST also selects the explicit server without reading the directory](#scenario-msky_host-also-selects-the-explicit-server-without-reading-the-directory)

## msky explicit login host
Source: `crates/misskey-terminal-client/e2e/atago/login-host.atago.yaml`
### Scenario: the explicit host is selected and skips the directory
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Stub HTTP server `hub` serves 1 canned route(s) at `${hub.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): msky --host ${api.url}
```

#### Then
- exit code is `0`
- mock `hub` received `/instances.json` exactly 0 time(s)
- mock `api` received `/api/miauth/local-session/check` exactly 1 time(s)

### Scenario: MSKY_HOST also selects the explicit server without reading the directory
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Stub HTTP server `hub` serves 1 canned route(s) at `${hub.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): msky
```

#### Then
- exit code is `0`
- mock `hub` received `/instances.json` exactly 0 time(s)
