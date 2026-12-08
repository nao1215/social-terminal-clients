# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr download location](#nstr-download-location): 1 scenario
  - [CLI and full screen save to Downloads nstr and explicit output still works](#scenario-cli-and-full-screen-save-to-downloads-nstr-and-explicit-output-still-works)

## nstr download location
Source: `crates/nostr-terminal-client/e2e/atago/download.atago.yaml`
### Scenario: CLI and full screen save to Downloads nstr and explicit output still works
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --pictures`.
- Environment variables are set: HOME, LC_ALL, NSTR_CONFIG_DIR, NSTR_GRAPHICS, XDG_CONFIG_HOME.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: HOME, LC_ALL, NSTR_CONFIG_DIR, NSTR_GRAPHICS, XDG_CONFIG_HOME.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_download_location.py" cli
# interactive (pty): nstr
python3 "${specdir}/testdata/check_download_location.py" tui
```

#### Then
- after `python3 "${specdir}/testdata/check_download_location.py" cli`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_download_location.py" tui`:
  - exit code is `0`
