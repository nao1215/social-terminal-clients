# atago Behavior Specs
## Summary
1 suite · 5 scenarios
## Contents
- [bsky moderation and link cards](#bsky-moderation-and-link-cards): 5 scenarios
  - [moderation and cards labels JSON](#scenario-moderation-and-cards-labels-json)
  - [moderation and cards labels text](#scenario-moderation-and-cards-labels-text)
  - [moderation and cards labels full screen](#scenario-moderation-and-cards-labels-full-screen)
  - [moderation and cards link card JSON](#scenario-moderation-and-cards-link-card-json)
  - [moderation and cards link card text](#scenario-moderation-and-cards-link-card-text)

## bsky moderation and link cards
Source: `crates/bluesky-terminal-client/e2e/atago/labels-links.atago.yaml`
### Scenario: moderation and cards labels JSON
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, LC_ALL.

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
bsky tl -n 1 --json
```

#### Then
- exit code is `0`
- stdout at `$.labels` equals `[sexual graphic-media porn]`; at `$.authorLabels` equals `[porn]`; at `$.cw` equals `sexual, graphic-media, porn`

### Scenario: moderation and cards labels text
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, LC_ALL.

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
bsky tl -n 1
```

#### Then
- exit code is `0`
- stdout does not contain `[nudity]`, matches `/(?m)^@a\.test[^\n]*\[sexual\] \[graphic-media\] \[porn\]$/`

### Scenario: moderation and cards labels full screen
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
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

### Scenario: moderation and cards link card JSON
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, LC_ALL.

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
bsky tl -n 1 --json
```

#### Then
- exit code is `0`
- stdout at `$.text` equals ``; at `$.link.title` equals `Card title`; at `$.link.description` equals `Card description`; at `$.link.uri` equals `https://example.invalid/card`

### Scenario: moderation and cards link card text
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/accounts.json` is created.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, LC_ALL.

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
bsky tl -n 1
```

#### Then
- exit code is `0`
- stdout contains `"Card title\nhttps://example.invalid/card"`
