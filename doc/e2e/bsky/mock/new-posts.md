# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky background arrivals](#bsky-background-arrivals): 1 scenario
  - [new arrivals stay held until R selects the newest entry](#scenario-new-arrivals-stay-held-until-r-selects-the-newest-entry)

## bsky background arrivals
Source: `crates/bluesky-terminal-client/e2e/atago/new-posts.atago.yaml`
### Scenario: new arrivals stay held until R selects the newest entry
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py" --arrivals bsky`.

#### When

```shell
# interactive (pty): bsky
python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" bsky after
```

#### Then
- after `interactive (pty): bsky`:
  - exit code is `0`
- after `python3 "${specdir}/../../../../scripts/e2e/check_refresh.py" bsky after`:
  - exit code is `0`
  - stdout contains `R refetched the timeline`
