# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [msky hashtag search](#msky-hashtag-search): 1 scenario
  - [a single hashtag uses tag search in CLI and full screen](#scenario-a-single-hashtag-uses-tag-search-in-cli-and-full-screen)

## msky hashtag search
Source: `crates/misskey-terminal-client/e2e/atago/search-tag.atago.yaml`
### Scenario: a single hashtag uses tag search in CLI and full screen
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search '#空' -n 1 --until-id tag2 --json --host ${api.url}
# interactive (pty): msky --host ${api.url}
```

#### Then
- after `msky search '#空' -n 1 --until-id tag2 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `tag1`
  - mock `api` received `/api/notes/search-by-tag`
- after `interactive (pty): msky --host ${api.url}`:
  - exit code is `0`
  - mock `api` received `/api/notes/search` exactly 0 time(s)
