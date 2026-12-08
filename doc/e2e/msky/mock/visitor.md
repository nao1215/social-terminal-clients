# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [msky visitor startup](#msky-visitor-startup): 2 scenarios
  - [escape from first login reads Local without an account](#scenario-escape-from-first-login-reads-local-without-an-account)
  - [a server with Local disabled opens Global for the visitor](#scenario-a-server-with-local-disabled-opens-global-for-the-visitor)

## msky visitor startup
Source: `crates/misskey-terminal-client/e2e/atago/visitor.atago.yaml`
### Scenario: escape from first login reads Local without an account
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): msky --host ${api.url}
```

#### Then
- exit code is `0`
- mock `api` received `/api/notes/timeline` exactly 0 time(s)

### Scenario: a server with Local disabled opens Global for the visitor
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): msky --host ${api.url}
```

#### Then
- exit code is `0`
- mock `api` received `/api/notes/timeline` exactly 0 time(s)
