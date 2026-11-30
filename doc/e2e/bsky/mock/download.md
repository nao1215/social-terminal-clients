# atago Behavior Specs
## Summary
1 suite · 21 scenarios
## Contents
- [bsky original downloads](#bsky-original-downloads): 21 scenarios
  - [original blobs resolve the author PDS and multiple posts and stdin reuse files](#scenario-original-blobs-resolve-the-author-pds-and-multiple-posts-and-stdin-reuse-files)
  - [image falls back when the original blob is unavailable](#scenario-image-falls-back-when-the-original-blob-is-unavailable)
  - [video is saved from the original blob without HLS](#scenario-video-is-saved-from-the-original-blob-without-hls)
  - [video falls back when the original blob is unavailable](#scenario-video-falls-back-when-the-original-blob-is-unavailable)
  - [list actions save every attachment with pictures disabled and no info file](#scenario-list-actions-save-every-attachment-with-pictures-disabled-and-no-info-file)
  - [author output directory and video filter save originals and info](#scenario-author-output-directory-and-video-filter-save-originals-and-info)
  - [HLS retry exhaustion saves the lower variant](#scenario-hls-retry-exhaustion-saves-the-lower-variant)
  - [HLS permanent 403 skips retries and reports lower variant in text output](#scenario-hls-permanent-403-skips-retries-and-reports-lower-variant-in-text-output)
  - [HLS all variants fail with post file variant segment and status](#scenario-hls-all-variants-fail-with-post-file-variant-segment-and-status)
  - [HLS oversized top variant never replaces a fitting original blob](#scenario-hls-oversized-top-variant-never-replaces-a-fitting-original-blob)
  - [HLS joined top variant exceeds the limit and lower fits](#scenario-hls-joined-top-variant-exceeds-the-limit-and-lower-fits)
  - [HLS every variant exceeds the limit and explains max-size](#scenario-hls-every-variant-exceeds-the-limit-and-explains-max-size)
  - [HLS full-screen d saves the lower variant](#scenario-hls-full-screen-d-saves-the-lower-variant)
  - [HLS middle segment recovers on the third attempt and playlist retries once](#scenario-hls-middle-segment-recovers-on-the-third-attempt-and-playlist-retries-once)
  - [HLS oversized blob falls through and an oversized individual segment falls back](#scenario-hls-oversized-blob-falls-through-and-an-oversized-individual-segment-falls-back)
  - [HLS author download honors a larger max-size for the original blob](#scenario-hls-author-download-honors-a-larger-max-size-for-the-original-blob)
  - [HLS only the middle segment fails twice then saves the complete top variant](#scenario-hls-only-the-middle-segment-fails-twice-then-saves-the-complete-top-variant)
  - [HLS author download falls back at its requested max-size](#scenario-hls-author-download-falls-back-at-its-requested-max-size)
  - [HLS viewer d saves a lower variant after the top segment exhausts retries](#scenario-hls-viewer-d-saves-a-lower-variant-after-the-top-segment-exhausts-retries)
  - [HLS full-screen d reports the top copy when the original is missing](#scenario-hls-full-screen-d-reports-the-top-copy-when-the-original-is-missing)
  - [direct HLS playlist reports a copy without a quality change](#scenario-direct-hls-playlist-reports-a-copy-without-a-quality-change)

## bsky original downloads
Source: `crates/bluesky-terminal-client/e2e/atago/download.atago.yaml`
### Scenario: original blobs resolve the author PDS and multiple posts and stdin reuse files
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

_stdin for `bsky`:_

```text
at://did:plc:alice/app.bsky.feed.post/p1
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 at://did:plc:alice/app.bsky.feed.post/p1 -o out --info --json
bsky download - -o out --json
```

#### Then
- after `bsky download at://did:plc:alice/app.bsky.feed.post/p1 at://did:plc:alice/app.bsky.feed.post/p1 -o out --info --json`:
  - exit code is `0`
  - stdout contains `"existing":true`
  - stderr equals an exact value
  - dir `out` contains `alice.test-p1-1.png`, contains `alice.test-p1.json`, has 2 entries
  - file `out/alice.test-p1.json` at `$.author` equals `alice.test`; at `$.text` equals `Original photo`; at `$.createdAt` equals `2026-11-30T00:00:00Z`
- after `bsky download - -o out --json`:
  - exit code is `0`
  - stdout at `$.existing` equals `true`; at `$.path` matches `/alice\.test-p1-1\.png$/`
  - mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 3 time(s)
  - mock `pds` received `/xrpc/com.atproto.sync.getBlob`
  - mock `pds` received `/xrpc/com.atproto.sync.getBlob`
  - mock `api` received `/cdn.png` exactly 0 time(s)

### Scenario: image falls back when the original blob is unavailable
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `expected` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out
```

#### Then
- after `bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json`:
  - exit code is `0`
  - stdout at `$.path` matches `/alice\.test-p1-1\.png$/`; at `$.existing` equals `false`
  - stderr contains `saved CDN copy`
  - file `out/alice.test-p1-1.png` is byte-identical to `expected`
  - mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)
- after `bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out`:
  - exit code is `0`
  - stderr contains `saved CDN copy`

### Scenario: video is saved from the original blob without HLS
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `expected` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `0`
- stdout at `$.path` matches `/alice\.test-p1-1\.mp4$/`; at `$.existing` equals `false`
- stderr equals an exact value
- file `out/alice.test-p1-1.mp4` is byte-identical to `expected`
- mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)
- mock `api` received `/master.m3u8` exactly 0 time(s)
- mock `api` received `/low.m3u8` exactly 0 time(s)

### Scenario: video falls back when the original blob is unavailable
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 5 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `expected` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out
```

#### Then
- after `bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json`:
  - exit code is `0`
  - stdout at `$.path` matches `/alice\.test-p1-1\.ts$/`; at `$.existing` equals `false`
  - stderr contains `saved HLS copy`
  - file `out/alice.test-p1-1.ts` is byte-identical to `expected`
  - mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)
  - mock `api` received `/master.m3u8` exactly 1 time(s)
  - mock `api` received `/low.m3u8` exactly 0 time(s)
- after `bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out`:
  - exit code is `0`
  - stderr contains `saved HLS copy`

### Scenario: list actions save every attachment with pictures disabled and no info file
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

_Fixture `cfg/settings.json`:_

```text
{"pictures":"off"}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- dir `out` contains `alice.test-p1-1.png`, contains `alice.test-p1-2.png`, has 2 entries
- mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 2 time(s)

### Scenario: author output directory and video filter save originals and info
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `expected` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky author alice.test --filter video -o out --info --json
```

#### Then
- exit code is `0`
- stdout at `$.path` matches `/alice\.test-p1-1\.mp4$/`; at `$.existing` equals `false`
- file `out/alice.test-p1-1.mp4` is byte-identical to `expected`
- mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)
- mock `api` received `/master.m3u8` exactly 0 time(s)
- mock `api` received `/low.m3u8` exactly 0 time(s)
- file `out/alice.test-p1.json` at `$.author` equals `alice.test`
- mock `api` received `/xrpc/app.bsky.feed.getAuthorFeed`

### Scenario: HLS retry exhaustion saves the lower variant
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `640x360`
- stderr contains `saved lower HLS variant`, `640x360`
- file `out/alice.test-p1-1.ts` equals exact bytes
- mock `api` received `/middle.ts` exactly 3 time(s)

### Scenario: HLS permanent 403 skips retries and reports lower variant in text output
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out
```

#### Then
- exit code is `0`
- stderr contains `saved lower HLS variant`, `640x360`
- file `out/alice.test-p1-1.ts` equals exact bytes
- mock `api` received `/middle.ts` exactly 1 time(s)

### Scenario: HLS all variants fail with post file variant segment and status
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `4`
- stderr contains `at://did:plc:alice/app.bsky.feed.post/p1`, `file 1`, `640x360`, `segment 1 of 1`, `HTTP 502`, does not contain `SECRET`
- mock `api` received `/middle.ts` exactly 3 time(s)

### Scenario: HLS oversized top variant never replaces a fitting original blob
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.
- Fixture file `expected` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json --max-size 1
```

#### Then
- exit code is `0`
- file `out/alice.test-p1-1.mp4` is byte-identical to `expected`
- mock `api` received `/master.m3u8` exactly 0 time(s)

### Scenario: HLS joined top variant exceeds the limit and lower fits
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json --max-size 1
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `640x360`
- stderr contains `saved lower HLS variant`, `640x360`
- file `out/alice.test-p1-1.ts` equals exact bytes

### Scenario: HLS every variant exceeds the limit and explains max-size
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 5 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json --max-size 1
```

#### Then
- exit code is `4`
- stderr contains `1 MB`, `--max-size`, `file 1`, `640x360`

### Scenario: HLS full-screen d saves the lower variant
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

_Fixture `cfg/settings.json`:_

```text
{"pictures":"off"}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- file `out/alice.test-p1-1.ts` equals exact bytes

### Scenario: HLS middle segment recovers on the third attempt and playlist retries once
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
python3 "${specdir}/testdata/download_retry.py" "${api.url}" bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `1920x1080`
- stderr does not contain `saved lower`
- file `out/alice.test-p1-1.ts` equals exact bytes
- file `retry-counts.json` at `$["/middle.ts"]` equals `3`; at `$["/high.m3u8"]` equals `2`
- mock `api` received `/low.m3u8` exactly 0 time(s)

### Scenario: HLS oversized blob falls through and an oversized individual segment falls back
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json --max-size 1
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `640x360`
- stderr contains `saved lower HLS variant`, `640x360`
- file `out/alice.test-p1-1.ts` equals exact bytes
- mock `api` received `/middle.ts` exactly 1 time(s)
- mock `pds` received `/xrpc/com.atproto.sync.getBlob` exactly 1 time(s)

### Scenario: HLS author download honors a larger max-size for the original blob
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 2 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky author alice.test --download out --max-size 2 --json
python3 -c "from pathlib import Path; assert Path('out/alice.test-p1-1.mp4').read_bytes() == b'x' * (1024 * 1024 + 1)"
```

#### Then
- after `bsky author alice.test --download out --max-size 2 --json`:
  - exit code is `0`
  - stdout at `$.path` matches `/alice\.test-p1-1\.mp4$/`
  - mock `api` received `/master.m3u8` exactly 0 time(s)
- after `python3 -c "from pathlib import Path; assert Path('out/alice.test-p1-1.mp4').read_bytes() == b'x' * (1024 * 1024 + 1)"`:
  - exit code is `0`

### Scenario: HLS only the middle segment fails twice then saves the complete top variant
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_E2E_FIXTURE_PLAYLIST_RETRY, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
python3 "${specdir}/testdata/download_retry.py" "${api.url}" bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `1920x1080`
- stderr does not contain `saved lower`
- file `out/alice.test-p1-1.ts` equals exact bytes
- file `retry-counts.json` at `$["/middle.ts"]` equals `3`; at `$["/high.m3u8"]` equals `1`
- mock `api` received `/low.m3u8` exactly 0 time(s)

### Scenario: HLS author download falls back at its requested max-size
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_E2E_DOWNLOAD_RETRY_MS, BSKY_PLC_DIRECTORY.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky author alice.test --download out --max-size 1 --json
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `640x360`
- stderr contains `saved lower HLS variant`, `640x360`
- file `out/alice.test-p1-1.ts` equals exact bytes

### Scenario: HLS viewer d saves a lower variant after the top segment exhausts retries
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 8 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.
- Fixture file `expected` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

_Fixture `cfg/settings.json`:_

```text
{"inline_video":false}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- file `out/alice.test-p1-1.ts` is byte-identical to `expected`

### Scenario: HLS full-screen d reports the top copy when the original is missing
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Fixture file `cfg/settings.json` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

_Fixture `cfg/settings.json`:_

```text
{"pictures":"off"}
```

#### When

```shell
# interactive (pty): bsky
```

#### Then
- exit code is `0`
- file `out/alice.test-p1-1.ts` equals exact bytes
- mock `api` received `/low.m3u8` exactly 0 time(s)

### Scenario: direct HLS playlist reports a copy without a quality change
#### Given
- Stub HTTP server `plc` serves 1 canned route(s) at `${plc.url}` and records every request (#24).
- Stub HTTP server `pds` serves 1 canned route(s) at `${pds.url}` and records every request (#24).
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/did_plc_me.json` is created.
- Environment variables are set: BSKY_CONFIG_DIR, BSKY_PLC_DIRECTORY.
- Fixture file `expected` is created.

#### Inputs
_Fixture `cfg/accounts/did_plc_me.json`:_

```text
{"service":"${api.url}","did":"did:plc:me","handle":"me.test","accessJwt":"acc","refreshJwt":"ref"}
```

#### When

```shell
bsky download at://did:plc:alice/app.bsky.feed.post/p1 -o out --json
```

#### Then
- exit code is `0`
- stdout at `$.variant` equals `null`
- stderr contains `saved HLS copy`, does not contain `saved lower HLS variant`
- file `out/alice.test-p1-1.ts` is byte-identical to `expected`
