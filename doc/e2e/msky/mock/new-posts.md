# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [msky background arrivals](#msky-background-arrivals): 1 scenario
  - [new arrivals stay held until R selects the newest entry](#scenario-new-arrivals-stay-held-until-r-selects-the-newest-entry)

## msky background arrivals
Source: `crates/misskey-terminal-client/e2e/atago/new-posts.atago.yaml`
### Scenario: new arrivals stay held until R selects the newest entry
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py" --arrivals msky`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): msky
python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" msky after
```

#### Then
- after `interactive (pty): msky`:
  - exit code is `0`
- after `python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" msky after`:
  - exit code is `0`
  - stdout contains `R refetched the timeline`
