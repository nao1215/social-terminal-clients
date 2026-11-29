# atago Behavior Specs
## Summary
1 suite · 24 scenarios

Tags: `behavior` (2), `heavy` (2), `usable` (19)
## Contents
- [bsky official PDS catalog](#bsky-official-pds-catalog): 24 scenarios
  - [usable: login with account password](#scenario-usable-login-with-account-password)
  - [usable: login with app password](#scenario-usable-login-with-app-password)
  - [usable: client post and delete persist in the own repository](#scenario-usable-client-post-and-delete-persist-in-the-own-repository)
  - [usable: client uploads an image blob and posts its alt text](#scenario-usable-client-uploads-an-image-blob-and-posts-its-alt-text)
  - [usable: repository reply on own post without AppView](#scenario-usable-repository-reply-on-own-post-without-appview)
  - [usable: repository like on own post without AppView](#scenario-usable-repository-like-on-own-post-without-appview)
  - [usable: repository repost on own post without AppView](#scenario-usable-repository-repost-on-own-post-without-appview)
  - [usable: profile record and own post record are readable](#scenario-usable-profile-record-and-own-post-record-are-readable)
  - [usable: account search requires AppView unless the local PDS serves it](#scenario-usable-account-search-requires-appview-unless-the-local-pds-serves-it)
  - [behavior: wrong password is refused without replacing the saved account](#scenario-behavior-wrong-password-is-refused-without-replacing-the-saved-account)
  - [behavior: PDS explicitly reports that AppView is absent](#scenario-behavior-pds-explicitly-reports-that-appview-is-absent)
  - [heavy: own repository pagination reads 106 records across two pages](#scenario-heavy-own-repository-pagination-reads-106-records-across-two-pages)
  - [heavy: client accepts 300 graphemes and rejects 301](#scenario-heavy-client-accepts-300-graphemes-and-rejects-301)
  - [usable: timeline requires AppView and is not tested by PDS](#scenario-usable-timeline-requires-appview-and-is-not-tested-by-pds)
  - [usable: notifications requires AppView and is not tested by PDS](#scenario-usable-notifications-requires-appview-and-is-not-tested-by-pds)
  - [usable: thread hydration requires AppView and is not tested by PDS](#scenario-usable-thread-hydration-requires-appview-and-is-not-tested-by-pds)
  - [usable: feed generators requires AppView and is not tested by PDS](#scenario-usable-feed-generators-requires-appview-and-is-not-tested-by-pds)
  - [usable: post search requires AppView and is not tested by PDS](#scenario-usable-post-search-requires-appview-and-is-not-tested-by-pds)
  - [usable: author feed requires AppView and is not tested by PDS](#scenario-usable-author-feed-requires-appview-and-is-not-tested-by-pds)
  - [usable: hydrated profile requires AppView and is not tested by PDS](#scenario-usable-hydrated-profile-requires-appview-and-is-not-tested-by-pds)
  - [usable: client reply hydration requires AppView and is not tested by PDS](#scenario-usable-client-reply-hydration-requires-appview-and-is-not-tested-by-pds)
  - [usable: client like hydration requires AppView and is not tested by PDS](#scenario-usable-client-like-hydration-requires-appview-and-is-not-tested-by-pds)
  - [usable: client repost hydration requires AppView and is not tested by PDS](#scenario-usable-client-repost-hydration-requires-appview-and-is-not-tested-by-pds)
  - [usable: background arrivals require getTimeline from AppView, absent on this PDS](#scenario-usable-background-arrivals-require-gettimeline-from-appview-absent-on-this-pds)

## bsky official PDS catalog
Source: `crates/bluesky-terminal-client/e2e/compat/pds.atago.yaml`

Secrets declared: `${env:BSKY_COMPAT_TOKEN}`, `${env:BSKY_COMPAT_PASSWORD}`, `${env:BSKY_COMPAT_APP_PASSWORD}`.
### Scenario: usable: login with account password
_tags: usable_
#### Inputs
_stdin for `bsky`:_

```text
${env:BSKY_COMPAT_PASSWORD}
```

#### When

```shell
bsky --json login alice.test --password-stdin
```

#### Then
- exit code is `0`
- stdout at `$.id` equals `${env:BSKY_COMPAT_DID}`

### Scenario: usable: login with app password
_tags: usable_
#### Inputs
_stdin for `bsky`:_

```text
${env:BSKY_COMPAT_APP_PASSWORD}
```

#### When

```shell
bsky --json login alice.test --password-stdin
```

#### Then
- exit code is `0`
- stdout at `$.id` equals `${env:BSKY_COMPAT_DID}`

### Scenario: usable: client post and delete persist in the own repository
_tags: usable_
#### When

```shell
bsky --json post "compat client post" --no-card
# capture ${uri} from stdout
# capture ${cid} from stdout
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1 via pds
bsky --json delete ${uri}
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100 via pds
```

#### Then
- after `bsky --json post "compat client post" --no-card`:
  - exit code is `0`
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1`:
  - HTTP status is `200`
  - body at `$.records[0].uri` equals `${uri}`; at `$.records[0].cid` equals `${cid}`; at `$.records[0].value.text` equals `compat client post`
- after `bsky --json delete ${uri}`:
  - exit code is `0`
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100`:
  - HTTP status is `200`
  - body does not contain `${uri}`

### Scenario: usable: client uploads an image blob and posts its alt text
_tags: usable_
#### When

```shell
bsky --json post "compat image" --no-card --image ${env:BSKY_COMPAT_ROOT}/crates/bluesky-terminal-client/e2e/atago/testdata/photo.png --alt "local picture"
# capture ${uri} from stdout
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1 via pds
# capture ${blob} from the response body
# HTTP GET /xrpc/com.atproto.sync.getBlob?did=${env:BSKY_COMPAT_DID}&cid=${blob} via pds
bsky --json delete ${uri}
```

#### Then
- after `bsky --json post "compat image" --no-card --image ${env:BSKY_COMPAT_ROOT}/crates/bluesky-terminal-client/e2e/atago/testdata/photo.png --alt "local picture"`:
  - exit code is `0`
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1`:
  - HTTP status is `200`
  - body at `$.records[0].uri` equals `${uri}`; at `$.records[0].value.embed.images[0].alt` equals `local picture`; at `$.records[0].value.embed.images[0].image.mimeType` equals `image/png`
- after `HTTP GET /xrpc/com.atproto.sync.getBlob?did=${env:BSKY_COMPAT_DID}&cid=${blob}`:
  - HTTP status is `200`
  - file `download.png` exists
- after `bsky --json delete ${uri}`:
  - exit code is `0`

#### Generated artifacts
- `download.png`

### Scenario: usable: repository reply on own post without AppView
_tags: usable_
#### When

```shell
# HTTP POST /xrpc/com.atproto.repo.putRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=compat-action via pds
# HTTP POST /xrpc/com.atproto.repo.deleteRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=compat-action via pds
```

#### Then
- after `HTTP POST /xrpc/com.atproto.repo.putRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=compat-action`:
  - HTTP status is `200`
  - body at `$.value.reply.parent.uri` equals `${env:BSKY_COMPAT_ROOT_URI}`
- after `HTTP POST /xrpc/com.atproto.repo.deleteRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=compat-action`:
  - HTTP status is `400`
  - body at `$.error` equals `InvalidRequest`; at `$.message` matches `/^Could not locate record:/`

### Scenario: usable: repository like on own post without AppView
_tags: usable_
#### When

```shell
# HTTP POST /xrpc/com.atproto.repo.putRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.like&rkey=compat-action via pds
# HTTP POST /xrpc/com.atproto.repo.deleteRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.like&rkey=compat-action via pds
```

#### Then
- after `HTTP POST /xrpc/com.atproto.repo.putRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.like&rkey=compat-action`:
  - HTTP status is `200`
  - body at `$.value.subject.uri` equals `${env:BSKY_COMPAT_ROOT_URI}`
- after `HTTP POST /xrpc/com.atproto.repo.deleteRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.like&rkey=compat-action`:
  - HTTP status is `400`
  - body at `$.error` equals `InvalidRequest`; at `$.message` matches `/^Could not locate record:/`

### Scenario: usable: repository repost on own post without AppView
_tags: usable_
#### When

```shell
# HTTP POST /xrpc/com.atproto.repo.putRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.repost&rkey=compat-action via pds
# HTTP POST /xrpc/com.atproto.repo.deleteRecord via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.repost&rkey=compat-action via pds
```

#### Then
- after `HTTP POST /xrpc/com.atproto.repo.putRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.repost&rkey=compat-action`:
  - HTTP status is `200`
  - body at `$.value.subject.uri` equals `${env:BSKY_COMPAT_ROOT_URI}`
- after `HTTP POST /xrpc/com.atproto.repo.deleteRecord`:
  - HTTP status is `200`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.repost&rkey=compat-action`:
  - HTTP status is `400`
  - body at `$.error` equals `InvalidRequest`; at `$.message` matches `/^Could not locate record:/`

### Scenario: usable: profile record and own post record are readable
_tags: usable_
#### When

```shell
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.actor.profile&rkey=self via pds
# HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=000-root via pds
```

#### Then
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.actor.profile&rkey=self`:
  - HTTP status is `200`
  - body at `$.value.displayName` equals `Compat Alice`
- after `HTTP GET /xrpc/com.atproto.repo.getRecord?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&rkey=000-root`:
  - HTTP status is `200`
  - body at `$.value.text` equals `compat root`

### Scenario: usable: account search requires AppView unless the local PDS serves it
_tags: usable · only when env BSKY_HAS_ACCOUNT_SEARCH is set_
#### When

```shell
bsky --json search alice --accounts
```

#### Then
- exit code is `0`
- stdout contains `alice.test`

### Scenario: behavior: wrong password is refused without replacing the saved account
_tags: behavior_
#### Inputs
_stdin for `bsky`:_

```text
incorrect-password
```

#### When

```shell
bsky --json login alice.test --password-stdin
bsky --json post "still authenticated" --no-card
# capture ${uri} from stdout
bsky --json delete ${uri}
```

#### Then
- after `bsky --json login alice.test --password-stdin`:
  - exit code is `4`
- after `bsky --json post "still authenticated" --no-card`:
  - exit code is `0`
- after `bsky --json delete ${uri}`:
  - exit code is `0`

### Scenario: behavior: PDS explicitly reports that AppView is absent
_tags: behavior_
#### When

```shell
# HTTP GET /xrpc/app.bsky.feed.getTimeline via pds
```

#### Then
- HTTP status is `400`
- body at `$.message` equals `No service configured for /`

### Scenario: heavy: own repository pagination reads 106 records across two pages
_tags: heavy_
#### When

```shell
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100 via pds
# capture ${cursor} from the response body
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100&cursor=${cursor} via pds
```

#### Then
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100`:
  - HTTP status is `200`
  - body at `$.records` has length 100; at `$.records[0].uri` equals `at://${env:BSKY_COMPAT_DID}/app.bsky.feed.post/000-root`; at `$.records[99].uri` equals `at://${env:BSKY_COMPAT_DID}/app.bsky.feed.post/000-page006`
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=100&cursor=${cursor}`:
  - HTTP status is `200`
  - body at `$.records` has length 6; at `$.records[0].uri` equals `at://${env:BSKY_COMPAT_DID}/app.bsky.feed.post/000-page005`; at `$.records[5].uri` equals `at://${env:BSKY_COMPAT_DID}/app.bsky.feed.post/000-page000`

### Scenario: heavy: client accepts 300 graphemes and rejects 301
_tags: heavy_
#### When

```shell
bsky --json post "漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢" --no-card
# capture ${uri} from stdout
# HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1 via pds
bsky --json delete ${uri}
bsky --json post "漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢" --no-card
```

#### Then
- after `bsky --json post "漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢" --no-card`:
  - exit code is `0`
- after `HTTP GET /xrpc/com.atproto.repo.listRecords?repo=${env:BSKY_COMPAT_DID}&collection=app.bsky.feed.post&limit=1`:
  - HTTP status is `200`
  - body at `$.records[0].value.text` equals `漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢`
- after `bsky --json delete ${uri}`:
  - exit code is `0`
- after `bsky --json post "漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢漢" --no-card`:
  - exit code is `1`

### Scenario: usable: timeline requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json timeline
```

#### Then
- exit code is `0`

### Scenario: usable: notifications requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json notifications
```

#### Then
- exit code is `0`

### Scenario: usable: thread hydration requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json thread ${env:BSKY_COMPAT_ROOT_URI}
```

#### Then
- exit code is `0`

### Scenario: usable: feed generators requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json feeds
```

#### Then
- exit code is `0`

### Scenario: usable: post search requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json search compat
```

#### Then
- exit code is `0`

### Scenario: usable: author feed requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json author alice.test
```

#### Then
- exit code is `0`

### Scenario: usable: hydrated profile requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json profile alice.test
```

#### Then
- exit code is `0`

### Scenario: usable: client reply hydration requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json post reply --reply ${env:BSKY_COMPAT_ROOT_URI} --no-card
```

#### Then
- exit code is `0`

### Scenario: usable: client like hydration requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json like ${env:BSKY_COMPAT_ROOT_URI}
```

#### Then
- exit code is `0`

### Scenario: usable: client repost hydration requires AppView and is not tested by PDS
_tags: usable · skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
bsky --json repost ${env:BSKY_COMPAT_ROOT_URI}
```

#### Then
- exit code is `0`

### Scenario: usable: background arrivals require getTimeline from AppView, absent on this PDS
_skipped when env BSKY_NO_APPVIEW is set_
#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
