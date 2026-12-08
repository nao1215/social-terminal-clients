# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr background arrivals](#nstr-background-arrivals): 1 scenario
  - [an event after EOSE stays held until R selects it](#scenario-an-event-after-eose-stays-held-until-r-selects-it)

## nstr background arrivals
Source: `crates/nostr-terminal-client/e2e/atago/new-posts.atago.yaml`
### Scenario: an event after EOSE stays held until R selects it
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --arrivals --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" nstr after
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" nstr after`:
  - exit code is `0`
  - stdout contains `R refetched the timeline`
