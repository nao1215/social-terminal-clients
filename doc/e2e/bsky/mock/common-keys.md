# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky shared screen keys](#bsky-shared-screen-keys): 1 scenario
  - [shared screen keys open from the timeline and stay text in editors](#scenario-shared-screen-keys-open-from-the-timeline-and-stay-text-in-editors)

## bsky shared screen keys
Source: `crates/bluesky-terminal-client/e2e/atago/common-keys.atago.yaml`
### Scenario: shared screen keys open from the timeline and stay text in editors
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"fake","refreshJwt":"fake"}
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
- mock `api` received `/xrpc/app.bsky.actor.getProfile` exactly 0 time(s)
