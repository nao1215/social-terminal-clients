# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky mouse](#bsky-mouse): 1 scenario
  - [mouse wheel tabs post selection activation and saved capture toggle](#scenario-mouse-wheel-tabs-post-selection-activation-and-saved-capture-toggle)

## bsky mouse
Source: `crates/bluesky-terminal-client/e2e/atago/mouse.atago.yaml`
### Scenario: mouse wheel tabs post selection activation and saved capture toggle
_skipped on Windows_
#### Given
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service": "${api.url}", "did": "did:plc:me", "handle": "me.test", "accessJwt": "fake", "refreshJwt": "fake"}
```

_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- file `cfg/settings.json` contains `"mouse": true`
