# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [msky continuation](#msky-continuation): 2 scenarios
  - [search author and timeline resume and keep JSON stdout clean](#scenario-search-author-and-timeline-resume-and-keep-json-stdout-clean)
  - [notifications and follow lists resume with relation IDs and short pages have no hint](#scenario-notifications-and-follow-lists-resume-with-relation-ids-and-short-pages-have-no-hint)

## msky continuation
Source: `crates/misskey-terminal-client/e2e/atago/continuation.atago.yaml`
### Scenario: search author and timeline resume and keep JSON stdout clean
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search sky -n 1 --cursor n3 --json --host ${api.url}
msky author alice -n 1 --cursor n3 --json --host ${api.url}
msky timeline local -n 1 --cursor n3 --json --host ${api.url}
```

#### Then
- after `msky search sky -n 1 --cursor n3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `n2`
  - stderr equals an exact value
  - mock `api` received `/api/notes/search`
- after `msky author alice -n 1 --cursor n3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `n2`
  - stderr equals an exact value
  - mock `api` received `/api/users/notes`
- after `msky timeline local -n 1 --cursor n3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `n2`
  - stderr equals an exact value
  - mock `api` received `/api/notes/local-timeline`

#### Expected output
_expected stderr:_

```text
next: --cursor n2
```

_expected stderr:_

```text
next: --cursor n2
```

_expected stderr:_

```text
next: --cursor n2
```

### Scenario: notifications and follow lists resume with relation IDs and short pages have no hint
#### Given
- Stub HTTP server `api` serves 5 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSKY_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky notifications -n 1 --cursor nt3 --json --host ${api.url}
msky followers alice -n 1 --cursor rel3 --json --host ${api.url}
msky follows alice -n 1 --cursor rel3 --json --host ${api.url}
msky search sky -n 5 --cursor n3 --json --host ${api.url}
```

#### Then
- after `msky notifications -n 1 --cursor nt3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `nt2`
  - stderr equals an exact value
  - mock `api` received `/api/i/notifications`
- after `msky followers alice -n 1 --cursor rel3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `bob`
  - stderr equals an exact value
  - mock `api` received `/api/users/followers`
- after `msky follows alice -n 1 --cursor rel3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `bob`
  - stderr equals an exact value
  - mock `api` received `/api/users/following`
- after `msky search sky -n 5 --cursor n3 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `last`
  - stderr is empty

#### Expected output
_expected stderr:_

```text
next: --cursor nt2
```

_expected stderr:_

```text
next: --cursor rel2
```

_expected stderr:_

```text
next: --cursor rel2
```

