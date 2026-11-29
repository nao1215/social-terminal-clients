# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [bsky continuation](#bsky-continuation): 2 scenarios
  - [continuation and read filters preserve the next unread post](#scenario-continuation-and-read-filters-preserve-the-next-unread-post)
  - [search parameters reach the API and invalid dates fail before a request](#scenario-search-parameters-reach-the-api-and-invalid-dates-fail-before-a-request)

## bsky continuation
Source: `crates/bluesky-terminal-client/e2e/atago/continuation.atago.yaml`
### Scenario: continuation and read filters preserve the next unread post
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/continuation_server.py" bsky`.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.

#### When

```shell
bsky search rust -n 2
bsky search rust --cursor 2 -n 2 --json
bsky search rust --exclude-author bot.test -n 1
bsky search rust --media -n 1
bsky search rust --video -n 1
bsky search rust --sort latest --since 2024-02-29 --until 2026-11-30T00:00:00Z --lang ja --author did:plc:alice --tag rust --tag cli -n 1
python3 -c 'import json; q=json.loads(open("requests.jsonl").readlines()[-1])["query"]; expected={"sort":["latest"],"since":["2024-02-29"],"until":["2026-11-30T00:00:00Z"],"lang":["ja"],"author":["did:plc:alice"],"tag":["rust","cli"]}; assert all(q.get(k)==v for k,v in expected.items()), q' 
```

#### Then
- after `bsky search rust -n 2`:
  - exit code is `0`
  - stdout contains `entry 1`, does not contain `entry 3`
  - stderr equals an exact value
- after `bsky search rust --cursor 2 -n 2 --json`:
  - exit code is `0`
  - stdout contains `entry 3`, does not contain `entry 0`, `entry 1`
  - stderr is empty
- after `bsky search rust --exclude-author bot.test -n 1`:
  - exit code is `0`
  - stdout contains `entry 1`, does not contain `entry 0`
  - stderr equals an exact value
- after `bsky search rust --media -n 1`:
  - exit code is `0`
  - stdout contains `entry 1`, does not contain `entry 0`
  - stderr equals an exact value
- after `bsky search rust --video -n 1`:
  - exit code is `0`
  - stdout contains `entry 2`, does not contain `entry 0`
  - stderr equals an exact value
- after `bsky search rust --sort latest --since 2024-02-29 --until 2026-11-30T00:00:00Z --lang ja --author did:plc:alice --tag rust --tag cli -n 1`:
  - exit code is `0`
- after `python3 -c 'import json; q=json.loads(open("requests.jsonl").readlines()[-1])["query"]; expected={"sort":["latest"],"since":["2024-02-29"],"until":["2026-11-30T00:00:00Z"],"lang":["ja"],"author":["did:plc:alice"],"tag":["rust","cli"]}; assert all(q.get(k)==v for k,v in expected.items()), q' `:
  - exit code is `0`

#### Expected output
_expected stderr:_

```text
next: --cursor 2
```

_expected stderr:_

```text
next: --cursor 2
```

_expected stderr:_

```text
next: --cursor 2
```

_expected stderr:_

```text
next: --cursor 3
```

### Scenario: search parameters reach the API and invalid dates fail before a request
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR.
- Environment variables are set: BSKY_CONFIG_DIR.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky search rust --sort top --since 2024-02-29 --until 2026-11-30T00:00:00Z --lang en --author alice.test --tag rust
bsky search rust --since 2025-02-29
```

#### Then
- after `bsky search rust --sort top --since 2024-02-29 --until 2026-11-30T00:00:00Z --lang en --author alice.test --tag rust`:
  - exit code is `0`
  - stdout is empty
  - stderr is empty
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
- after `bsky search rust --since 2025-02-29`:
  - exit code is `1`
  - stderr contains `ISO 8601`
  - mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 1 time(s)
