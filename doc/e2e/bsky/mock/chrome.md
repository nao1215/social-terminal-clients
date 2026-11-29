# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky narrow screen chrome](#bsky-narrow-screen-chrome): 1 scenario
  - [complete composer hints and picture capability in help at 80 columns](#scenario-complete-composer-hints-and-picture-capability-in-help-at-80-columns)

## bsky narrow screen chrome
Source: `crates/bluesky-terminal-client/e2e/atago/chrome.atago.yaml`
### Scenario: complete composer hints and picture capability in help at 80 columns
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"test","refreshJwt":"test"}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"did:plc:me"}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
