# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr inline video](#nstr-inline-video): 1 scenario
  - [selected inline video restores thumbnails and settings survive restart](#scenario-selected-inline-video-restores-thumbnails-and-settings-survive-restart)

## nstr inline video
Source: `crates/nostr-terminal-client/e2e/atago/inline-video.atago.yaml`
### Scenario: selected inline video restores thumbnails and settings survive restart
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --inline-video`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
# interactive (pty): nstr
# interactive (pty): nstr
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
  - file `cfg/settings.json` at `$.inlineVideo` equals `false`
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
  - file `cfg/settings.json` at `$.inlineVideo` equals `false`
  - file `images.jsonl` does not contain `/never.mp4`
