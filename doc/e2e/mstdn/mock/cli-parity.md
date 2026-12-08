# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn CLI parity](#mstdn-cli-parity): 1 scenario
  - [thread limit counts replies and preserves ancestors and focal post](#scenario-thread-limit-counts-replies-and-preserves-ancestors-and-focal-post)

## mstdn CLI parity
Source: `crates/mastodon-terminal-client/e2e/atago/cli-parity.atago.yaml`
### Scenario: thread limit counts replies and preserves ancestors and focal post
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn thread focal --host ${api.url} -n 1 --json
mstdn thread focal --host ${api.url} -n 1 
mstdn thread focal --host ${api.url} -n 0
```

#### Then
- after `mstdn thread focal --host ${api.url} -n 1 --json`:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `mstdn thread focal --host ${api.url} -n 1 `:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `mstdn thread focal --host ${api.url} -n 0`:
  - exit code is `1`
