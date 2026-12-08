# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [msky specified recipients](#msky-specified-recipients): 1 scenario
  - [specified post reply and quote validate locally and resolve recipients before writes](#scenario-specified-post-reply-and-quote-validate-locally-and-resolve-recipients-before-writes)

## msky specified recipients
Source: `crates/misskey-terminal-client/e2e/atago/recipients.atago.yaml`

Secrets declared: `recipient-fixture`.
### Scenario: specified post reply and quote validate locally and resolve recipients before writes
#### Given
- Stub HTTP server `api` serves 5 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSKY_CONFIG_DIR, MSKY_HOST, MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky post private --visibility specified --json
msky post private --to @bob --json
msky post private --visibility home --to @bob --json
msky post private --visibility followers --to @bob --json
msky post private --visibility specified --to "bad name" --json
msky post private --visibility specified --to @bob --to @bob@remote.test --dry-run --json
msky post private --visibility specified --to @bob  --json
msky post private --visibility specified --to @bob --reply original --json
msky post private --visibility specified --to @bob --quote original --json
```

#### Then
- after `msky post private --visibility specified --json`:
  - exit code is `1`
- after `msky post private --to @bob --json`:
  - exit code is `1`
- after `msky post private --visibility home --to @bob --json`:
  - exit code is `1`
- after `msky post private --visibility followers --to @bob --json`:
  - exit code is `1`
- after `msky post private --visibility specified --to "bad name" --json`:
  - exit code is `1`
  - mock `api` received `/api/i` exactly 0 time(s)
  - mock `api` received `/api/meta` exactly 0 time(s)
  - mock `api` received `/api/users/show` exactly 0 time(s)
  - mock `api` received `/api/drive/files/create` exactly 0 time(s)
  - mock `api` received `/api/notes/create` exactly 0 time(s)
- after `msky post private --visibility specified --to @bob --to @bob@remote.test --dry-run --json`:
  - exit code is `0`
  - stdout at `$.post.visibleUserIds` equals `[recipient]`
  - mock `api` received `/api/notes/create` exactly 0 time(s)
- after `msky post private --visibility specified --to @bob  --json`:
  - exit code is `0`
  - stdout at `$.visibleUserIds` equals `[recipient]`
  - mock `api` received `/api/notes/create`
- after `msky post private --visibility specified --to @bob --reply original --json`:
  - exit code is `0`
  - stdout at `$.visibleUserIds` equals `[recipient]`
  - mock `api` received `/api/notes/create`
- after `msky post private --visibility specified --to @bob --quote original --json`:
  - exit code is `0`
  - stdout at `$.visibleUserIds` equals `[recipient]`
  - mock `api` received `/api/notes/create`
  - mock `api` received `/api/notes/create` exactly 3 time(s)
