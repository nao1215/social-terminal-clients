# atago Behavior Specs
## Summary
1 suite · 4 scenarios
## Contents
- [mstdn download](#mstdn-download): 4 scenarios
  - [download saves each file of a post, and the boosted post's for a boost](#scenario-download-saves-each-file-of-a-post-and-the-boosted-posts-for-a-boost)
  - [a post with only a link and a card keeps both as links, not a usage error](#scenario-a-post-with-only-a-link-and-a-card-keeps-both-as-links-not-a-usage-error)
  - [author --download saves the files of the account's posts](#scenario-author---download-saves-the-files-of-the-accounts-posts)
  - [download into an unwritable directory exits 3 without a partial file](#scenario-download-into-an-unwritable-directory-exits-3-without-a-partial-file)

## mstdn download
Source: `crates/mastodon-terminal-client/e2e/atago/download.atago.yaml`
### Scenario: download saves each file of a post, and the boosted post's for a boost
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `want/photo.png` is created.
- Fixture file `want/clip.mp4` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: MSTDN_DOWNLOAD_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn download 300 -o 写真 --host ${api.url}
mstdn download ${api.url}/@alice/300 -o 写真 --json
mstdn download 301 --host ${api.url}
```

#### Then
- after `mstdn download 300 -o 写真 --host ${api.url}`:
  - exit code is `0`
  - stdout matches `/^写真[/\\]bob_far.test-299-1\.png\n写真[/\\]bob_far.test-299-2\.mp4\n$/`
  - file `写真/bob_far.test-299-1.png` is byte-identical to `want/photo.png`
  - file `写真/bob_far.test-299-2.mp4` is byte-identical to `want/clip.mp4`
- after `mstdn download ${api.url}/@alice/300 -o 写真 --json`:
  - exit code is `0`
  - stdout matches `/"existing":true,"path":"写真(/|\\\\)bob_far.test-299-1\.png","postId":"299","type":"image","url":"http://127\.0\.0\.1:[0-9]+/files/original/a\.png"/`
- after `mstdn download 301 --host ${api.url}`:
  - exit code is `1`
  - stderr contains `error: ${api.url}/@alice/301 has no files`

### Scenario: a post with only a link and a card keeps both as links, not a usage error
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
mstdn download 302 -o out --info --json --host ${api.url}
```

#### Then
- exit code is `0`
- stdout matches `/^\{"postId":"302","reason":"local","type":"card","url":"http://127\.0\.0\.1:[0-9]+/card\.png"\}\n\{"postId":"302","reason":"local","type":"link","url":"http://127\.0\.0\.1:[0-9]+/v\.mp4"\}\n$/`
- stderr is empty
- file `out/alice-302.json` at `$.links` equals `[${api.url}/v.mp4]`
- mock `api` received `/v.mp4` exactly 0 time(s)
- mock `api` received `/card.png` exactly 0 time(s)

### Scenario: author --download saves the files of the account's posts
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: MSTDN_DOWNLOAD_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Fixture file `want/photo.png` is created.

#### When

```shell
mstdn author alice --download --info -n 2 --host ${api.url}
```

#### Then
- exit code is `0`
- stdout matches `/dl[/\\]alice-12-1\.png\n$/`
- file `dl/alice-12-1.png` is byte-identical to `want/photo.png`
- file `dl/alice-12.json` at `$.author` equals `alice`

### Scenario: download into an unwritable directory exits 3 without a partial file
_skipped on Windows_
#### Given
- Stub HTTP server `api` serves 4 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LANG, LC_ALL, MSKY_SERVERS_URL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 -c "from pathlib import Path; p=Path('locked'); p.mkdir(); p.chmod(0o555)"
mstdn download 300 --host ${api.url} -o locked
python3 -c "from pathlib import Path; Path('locked').chmod(0o755)"
```

#### Then
- after `python3 -c "from pathlib import Path; p=Path('locked'); p.mkdir(); p.chmod(0o555)"`:
  - exit code is `0`
- after `mstdn download 300 --host ${api.url} -o locked`:
  - exit code is `3`
  - stderr contains `error:`, `Permission denied`
  - dir `locked` has 0 entries
- after `python3 -c "from pathlib import Path; Path('locked').chmod(0o755)"`:
  - exit code is `0`
