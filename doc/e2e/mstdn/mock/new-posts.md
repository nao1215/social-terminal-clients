# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn background arrivals](#mstdn-background-arrivals): 1 scenario
  - [new arrivals stay held until R selects the newest entry](#scenario-new-arrivals-stay-held-until-r-selects-the-newest-entry)

## mstdn background arrivals
Source: `crates/mastodon-terminal-client/e2e/atago/new-posts.atago.yaml`
### Scenario: new arrivals stay held until R selects the newest entry
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py" --arrivals mstdn`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): mstdn
python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" mstdn after
```

#### Then
- after `interactive (pty): mstdn`:
  - exit code is `0`
- after `python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" mstdn after`:
  - exit code is `0`
  - stdout contains `R refetched the timeline`
