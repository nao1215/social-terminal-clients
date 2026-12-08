# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [msky CLI parity](#msky-cli-parity): 2 scenarios
  - [thread limit counts replies and preserves ancestors and focal post](#scenario-thread-limit-counts-replies-and-preserves-ancestors-and-focal-post)
  - [download info saves shared metadata for the attachment owner and reuses it](#scenario-download-info-saves-shared-metadata-for-the-attachment-owner-and-reuses-it)

## msky CLI parity
Source: `crates/misskey-terminal-client/e2e/atago/cli-parity.atago.yaml`
### Scenario: thread limit counts replies and preserves ancestors and focal post
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky thread focal --host ${api.url} -n 1 --json
msky thread focal --host ${api.url} -n 1 
msky thread focal --host ${api.url} -n 0
```

#### Then
- after `msky thread focal --host ${api.url} -n 1 --json`:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `msky thread focal --host ${api.url} -n 1 `:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `msky thread focal --host ${api.url} -n 0`:
  - exit code is `1`

### Scenario: download info saves shared metadata for the attachment owner and reuses it
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky download outer --info -o out --json --host ${api.url}
msky download outer --info -o out --json --host ${api.url}
```

#### Then
- after `msky download outer --info -o out --json --host ${api.url}`:
  - exit code is `0`
  - file `out/alice_remote.test-n1.json` at `$.uri` equals `https://remote.test/notes/n1`; at `$.url` equals `${api.url}/notes/n1`; at `$.author` equals `alice@remote.test`; at `$.createdAt` equals `2026-01-01T00:00:00Z`; at `$.text` equals `saved text`
- after `msky download outer --info -o out --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.existing` equals `true`
  - dir `out` has 2 entries
