# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [msky inline video](#msky-inline-video): 1 scenario
  - [selected inline video restores thumbnails and settings survive restart](#scenario-selected-inline-video-restores-thumbnails-and-settings-survive-restart)

## msky inline video
Source: `crates/misskey-terminal-client/e2e/atago/inline-video.atago.yaml`
### Scenario: selected inline video restores thumbnails and settings survive restart
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service":"${api.url}","userId":"me","username":"me","token":"inline-fixture"}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

#### When

```shell
# interactive (pty): msky
# interactive (pty): msky
# interactive (pty): msky
```

#### Then
- after `interactive (pty): msky`:
  - exit code is `0`
  - file `cfg/settings.json` at `$.inlineVideo` equals `false`
- after `interactive (pty): msky`:
  - exit code is `0`
- after `interactive (pty): msky`:
  - exit code is `0`
  - file `cfg/settings.json` at `$.inlineVideo` equals `false`
  - mock `api` received `/never.mp4` exactly 0 time(s)
  - mock `api` received `/clip.mp4` exactly 3 time(s)
