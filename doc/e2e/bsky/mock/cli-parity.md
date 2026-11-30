# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky CLI parity](#bsky-cli-parity): 1 scenario
  - [thread limit counts replies and preserves ancestors and focal post](#scenario-thread-limit-counts-replies-and-preserves-ancestors-and-focal-post)

## bsky CLI parity
Source: `crates/bluesky-terminal-client/e2e/atago/cli-parity.atago.yaml`
### Scenario: thread limit counts replies and preserves ancestors and focal post
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PUBLIC_API.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PUBLIC_API.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PUBLIC_API.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PUBLIC_API.

#### When

```shell
bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 --json
bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 
bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 --raw
bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 0
```

#### Then
- after `bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 --json`:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 `:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 1 --raw`:
  - exit code is `0`
  - stdout contains `ancestor`, does not contain `reply-two`
  - stdout contains `focal`, does not contain `reply-three`
  - stdout contains `reply-one`
- after `bsky thread at://did:plc:alice/app.bsky.feed.post/focal --service ${api.url} -n 0`:
  - exit code is `1`
