# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky Japanese shared help](#bsky-japanese-shared-help): 1 scenario
  - [Japanese shared help text](#scenario-japanese-shared-help-text)

## bsky Japanese shared help
Source: `crates/bluesky-terminal-client/e2e/atago/help-i18n.atago.yaml`
### Scenario: Japanese shared help text
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with a cleared environment (passing through: PATH, HOME, USERPROFILE, APPDATA, LOCALAPPDATA).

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
