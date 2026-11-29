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
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): msky
```

#### Then
- exit code is `0`
