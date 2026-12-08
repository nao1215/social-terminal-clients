# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn continuation](#mstdn-continuation): 1 scenario
  - [continuation and read filters preserve the next unread post](#scenario-continuation-and-read-filters-preserve-the-next-unread-post)

## mstdn continuation
Source: `crates/mastodon-terminal-client/e2e/atago/continuation.atago.yaml`
### Scenario: continuation and read filters preserve the next unread post
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/continuation_server.py" mstdn`.
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn timeline public --host ${server_url} -n 2
mstdn timeline public --host ${server_url} --cursor 2 -n 2 --json
mstdn timeline public --host ${server_url} --exclude-author @bot -n 1
```

#### Then
- after `mstdn timeline public --host ${server_url} -n 2`:
  - exit code is `0`
  - stdout contains `entry 1`, does not contain `entry 3`
  - stderr equals an exact value
- after `mstdn timeline public --host ${server_url} --cursor 2 -n 2 --json`:
  - exit code is `0`
  - stdout contains `entry 3`, does not contain `entry 0`, `entry 1`
  - stderr is empty
- after `mstdn timeline public --host ${server_url} --exclude-author @bot -n 1`:
  - exit code is `0`
  - stdout contains `entry 1`, does not contain `entry 0`
  - stderr equals an exact value

#### Expected output
_expected stderr:_

```text
next: --cursor 2
```

_expected stderr:_

```text
next: --cursor 2
```

