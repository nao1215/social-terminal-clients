# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [msky download reuse](#msky-download-reuse): 2 scenarios
  - [repeated downloads reuse bytes and changed bytes use numbered author names](#scenario-repeated-downloads-reuse-bytes-and-changed-bytes-use-numbered-author-names)
  - [full screen downloads name the file and reuse it across visits](#scenario-full-screen-downloads-name-the-file-and-reuse-it-across-visits)

## msky download reuse
Source: `crates/misskey-terminal-client/e2e/atago/download-reuse.atago.yaml`
### Scenario: repeated downloads reuse bytes and changed bytes use numbered author names
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `out/alice-n1-1.png` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `out/alice-n1-1.png`:_

```text
different bytes
```

#### When

```shell
msky download n1 -o out --json --host ${api.url}
msky download n1 -o out --json --host ${api.url}
```

#### Then
- after `msky download n1 -o out --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.path` matches `/alice-n1-1-2\.png$/`; at `$.existing` equals `false`
- after `msky download n1 -o out --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.path` matches `/alice-n1-1-2\.png$/`; at `$.existing` equals `true`
  - file `out/alice-n1-1.png` equals exact bytes
  - file `out/alice-n1-1-2.png` is exactly 242 bytes
  - dir `out` has 2 entries

### Scenario: full screen downloads name the file and reuse it across visits
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

#### When

```shell
# interactive (pty): msky --host ${api.url}
# interactive (pty): msky --host ${api.url}
```

#### Then
- after `interactive (pty): msky --host ${api.url}`:
  - exit code is `0`
- after `interactive (pty): msky --host ${api.url}`:
  - exit code is `0`
  - file `dl/alice-n1-1.png` is exactly 242 bytes
  - dir `dl` has 1 entry
