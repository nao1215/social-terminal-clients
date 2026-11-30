# atago Behavior Specs
## Summary
1 suite · 9 scenarios
## Contents
- [bsky visitor mode](#bsky-visitor-mode): 9 scenarios
  - [visitors read author feeds without credentials](#scenario-visitors-read-author-feeds-without-credentials)
  - [visitors read profiles without credentials](#scenario-visitors-read-profiles-without-credentials)
  - [visitors read threads without credentials](#scenario-visitors-read-threads-without-credentials)
  - [visitors read single notes without credentials](#scenario-visitors-read-single-notes-without-credentials)
  - [visitors read account search without credentials](#scenario-visitors-read-account-search-without-credentials)
  - [visitor post search explains login and public alternatives](#scenario-visitor-post-search-explains-login-and-public-alternatives)
  - [private commands retain the missing account error](#scenario-private-commands-retain-the-missing-account-error)
  - [visitors download original blobs from the author PDS](#scenario-visitors-download-original-blobs-from-the-author-pds)
  - [visitor view opens authors and threads and keeps login reachable](#scenario-visitor-view-opens-authors-and-threads-and-keeps-login-reachable)

## bsky visitor mode
Source: `crates/bluesky-terminal-client/e2e/atago/visitor.atago.yaml`
### Scenario: visitors read author feeds without credentials
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky author alice.test -n 1 --json
```

#### Then
- exit code is `0`
- stdout at `$.text` equals `Visitor public post`
- mock `api` received `/xrpc/app.bsky.feed.getAuthorFeed` exactly 1 time(s)

### Scenario: visitors read profiles without credentials
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky profile alice.test --json
```

#### Then
- exit code is `0`
- stdout at `$.id` equals `did:plc:alice`
- mock `api` received `/xrpc/app.bsky.actor.getProfile` exactly 1 time(s)

### Scenario: visitors read threads without credentials
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky thread at://did:plc:alice/app.bsky.feed.post/p1 --json
```

#### Then
- exit code is `0`
- stdout at `$.text` equals `Visitor public post`
- mock `api` received `/xrpc/app.bsky.feed.getPostThread` exactly 1 time(s)

### Scenario: visitors read single notes without credentials
#### Given
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky note https://bsky.app/profile/alice.test/post/p1 --json
```

#### Then
- exit code is `0`
- stdout at `$.text` equals `Visitor public post`
- mock `api` received `/xrpc/com.atproto.identity.resolveHandle` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.feed.getPosts` exactly 1 time(s)

### Scenario: visitors read account search without credentials
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky search alice --accounts -n 1 --json
```

#### Then
- exit code is `0`
- stdout at `$.id` equals `did:plc:alice`
- mock `api` received `/xrpc/app.bsky.actor.searchActors` exactly 1 time(s)

### Scenario: visitor post search explains login and public alternatives
#### Given
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky search rust -n 5 --json
```

#### Then
- exit code is `1`
- stdout contains `error`
- stderr contains `post search`, `bsky login`, `author`, `thread`

### Scenario: private commands retain the missing account error
#### Given
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky timeline
bsky profile
bsky whoami
bsky notifications
bsky post --no-card hello
bsky like at://did:plc:alice/app.bsky.feed.post/p1
bsky chat
```

#### Then
- after `bsky timeline`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky profile`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky whoami`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky notifications`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky post --no-card hello`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky like at://did:plc:alice/app.bsky.feed.post/p1`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`
- after `bsky chat`:
  - exit code is `1`
  - stderr contains `no account is logged in`, `bsky login`

### Scenario: visitors download original blobs from the author PDS
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `expected` is created.
- Environment variables are set: BSKY_CACHE_DIR, BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY, BSKY_PUBLIC_API, BSKY_SERVICE, TZ.

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --info --json
```

#### Then
- exit code is `0`
- file `out/alice.test-p1-1.png` is byte-identical to `expected`
- mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.feed.getPosts` exactly 1 time(s)
- mock `api` received `/cdn.png` exactly 0 time(s)

### Scenario: visitor view opens authors and threads and keeps login reachable
_skipped on Windows_
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- mock `api` received `/xrpc/app.bsky.actor.searchActors` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.actor.getProfile` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.feed.getAuthorFeed` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.feed.getPostThread` exactly 1 time(s)
- mock `api` received `/xrpc/app.bsky.feed.searchPosts` exactly 0 time(s)
