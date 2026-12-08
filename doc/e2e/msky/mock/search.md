# atago Behavior Specs
## Summary
1 suite · 5 scenarios
## Contents
- [msky search](#msky-search): 5 scenarios
  - [search sends the query as typed and prints what matched](#scenario-search-sends-the-query-as-typed-and-prints-what-matched)
  - [a search still turned away after three waits fails with the server's words](#scenario-a-search-still-turned-away-after-three-waits-fails-with-the-servers-words)
  - [a server that disables search says so, and an empty query asks nothing](#scenario-a-server-that-disables-search-says-so-and-an-empty-query-asks-nothing)
  - [search --accounts finds accounts by name and goes on by offset](#scenario-search---accounts-finds-accounts-by-name-and-goes-on-by-offset)
  - [search --accounts that a server refuses a visitor asks to log in](#scenario-search---accounts-that-a-server-refuses-a-visitor-asks-to-log-in)

## msky search
Source: `crates/misskey-terminal-client/e2e/atago/search.atago.yaml`
### Scenario: search sends the query as typed and prints what matched
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- Environment variables are set: TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search "猫 🐈‍⬛" -n 5 --host ${api.url}
msky search "猫 🐈‍⬛" -n 1 --json --host ${api.url}
```

#### Then
- after `msky search "猫 🐈‍⬛" -n 5 --host ${api.url}`:
  - exit code is `0`
  - stdout equals an exact value
  - mock `api` received `/api/notes/search` exactly 2 time(s)
- after `msky search "猫 🐈‍⬛" -n 1 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `s2`; at `$.user.host` equals `misskey.design`; at `$.user.name` equals `キャロル🇰🇷`; at `$.likeCount` equals `1`; at `$.files` has length 0

#### Expected output
_expected stdout:_

```text
キャロル🇰🇷 @carol@misskey.design · 2026-09-20 10:00
猫 🐈‍⬛ を見た
❤️ 1
♡ 1  ⟳ 0  ↩ 0
${api.url}/notes/s2
```

### Scenario: a search still turned away after three waits fails with the server's words
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search "ユリア・ノヴァ 👨‍👩‍👧" --host ${api.url}
```

#### Then
- exit code is `4`
- stdout is empty
- stderr equals an exact value
- completes in at least 8s
- mock `api` received `/api/notes/search` exactly 4 time(s)

#### Expected output
_expected stderr:_

```text
127.0.0.1:${api.port} asks to wait; trying again in 2 s
127.0.0.1:${api.port} asks to wait; trying again in 2 s
127.0.0.1:${api.port} asks to wait; trying again in 4 s
error: notes/search failed: RATE_LIMIT_EXCEEDED: Rate limit exceeded. Please try again later.
hint: 127.0.0.1:${api.port} limits how often it is asked; wait a while and try again
```

### Scenario: a server that disables search says so, and an empty query asks nothing
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search rust --host ${api.url}
msky search "  " --host ${api.url}
```

#### Then
- after `msky search rust --host ${api.url}`:
  - exit code is `4`
  - stderr equals an exact value
- after `msky search "  " --host ${api.url}`:
  - exit code is `1`
  - stderr equals an exact value
  - mock `api` received `/api/notes/search` exactly 1 time(s)

#### Expected output
_expected stderr:_

```text
error: notes/search failed: UNAVAILABLE: Search of notes unavailable.
hint: note search is unavailable for this account on 127.0.0.1:${api.port}; the server's role policy controls search access
```

_expected stderr:_

```text
error: the search query is empty
```

### Scenario: search --accounts finds accounts by name and goes on by offset
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search "Shigeru Miyamoto" --accounts -n 2 --host ${api.url}
msky search "Shigeru Miyamoto" --accounts -n 1 --cursor 2 --json --host ${api.url}
```

#### Then
- after `msky search "Shigeru Miyamoto" --accounts -n 2 --host ${api.url}`:
  - exit code is `0`
  - stdout equals an exact value
  - stderr equals an exact value
  - mock `api` received `/api/users/search` exactly 1 time(s)
- after `msky search "Shigeru Miyamoto" --accounts -n 1 --cursor 2 --json --host ${api.url}`:
  - exit code is `0`
  - stdout at `$.id` equals `u1`; at `$.username` equals `miyamoto`; at `$.host` equals `127.0.0.1:${api.port}`; at `$.name` equals `宮本 茂 🍄`; at `$.url` equals `${api.url}/@miyamoto`; at `$.postsCount` equals `45`; at `$.following` equals `false`
  - stderr equals an exact value
  - mock `api` received `/api/users/search` exactly 2 time(s)

#### Expected output
_expected stdout:_

```text
宮本 茂 🍄 @miyamoto@127.0.0.1:${api.port}
${api.url}/@miyamoto
12 followers  3 following  45 notes

ゲームを作っています 🎮
Shigeru 👨‍👩‍👧 @shigeru@misskey.design
${api.url}/@shigeru@misskey.design
0 followers  0 following  0 notes
```

_expected stderr:_

```text
next: --cursor 2
```

_expected stderr:_

```text
next: --cursor 3
```

### Scenario: search --accounts that a server refuses a visitor asks to log in
#### Given
- Stub HTTP server `api` serves 1 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
msky search miyamoto --accounts --host ${api.url}
msky search miyamoto --accounts --cursor 9abc --host ${api.url}
```

#### Then
- after `msky search miyamoto --accounts --host ${api.url}`:
  - exit code is `4`
  - stdout is empty
  - stderr equals an exact value
- after `msky search miyamoto --accounts --cursor 9abc --host ${api.url}`:
  - exit code is `1`
  - stderr contains `` --cursor with --accounts takes the offset `next:` printed ``
  - mock `api` received `/api/users/search` exactly 1 time(s)

#### Expected output
_expected stderr:_

```text
error: users/search failed: Cannot read properties of null (reading 'id')
hint: 127.0.0.1:${api.port} may search accounts only for an account that is logged in; run `msky login --host 127.0.0.1:${api.port}`
```

