# atago Behavior Specs
## Summary
1 suite · 9 scenarios
## Contents
- [nstr post](#nstr-post): 9 scenarios
  - [post signs the note and the relay accepts it](#scenario-post-signs-the-note-and-the-relay-accepts-it)
  - [a note the relay rejects is exit 4](#scenario-a-note-the-relay-rejects-is-exit-4)
  - [posting without keyFile is exit 1 and sends nothing](#scenario-posting-without-keyfile-is-exit-1-and-sends-nothing)
  - [a key file others can read is exit 3 and sends nothing](#scenario-a-key-file-others-can-read-is-exit-3-and-sends-nothing)
  - [dry run prints the draft without config or attachments on disk](#scenario-dry-run-prints-the-draft-without-config-or-attachments-on-disk)
  - [dry run shows local relay hosts and the public key without a signer](#scenario-dry-run-shows-local-relay-hosts-and-the-public-key-without-a-signer)
  - [dry run json has the shared draft keys and the older keys with a saved account](#scenario-dry-run-json-has-the-shared-draft-keys-and-the-older-keys-with-a-saved-account)
  - [dry run json without a saved account has a null username](#scenario-dry-run-json-without-a-saved-account-has-a-null-username)
  - [a multi-line note keeps its newline as an argument and from stdin](#scenario-a-multi-line-note-keeps-its-newline-as-an-argument-and-from-stdin)

## nstr post
Source: `crates/nostr-terminal-client/e2e/atago/post.atago.yaml`
### Scenario: post signs the note and the relay accepts it
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --dead`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr post "新しい記事 🐈‍⬛ https://debimate.jp/post/a/"
nstr post "二つ目 👨‍👩‍👧" --json
```

#### Then
- after `nstr post "新しい記事 🐈‍⬛ https://debimate.jp/post/a/"`:
  - exit code is `0`
  - stdout matches `/^nostr:note1[02-9ac-hj-np-z]{58}\n$/`
  - stderr contains `warning: ws://127.0.0.1:`, does not contain `${relay}`
  - file `published.json` at `$.content` equals `新しい記事 🐈‍⬛ https://debimate.jp/post/a/`; at `$.kind` equals `1`; at `$.tags` equals `[]`; at `$.pubkey` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`
- after `nstr post "二つ目 👨‍👩‍👧" --json`:
  - exit code is `0`
  - stdout at `$.action` equals `post`; at `$.acceptedRelays` equals `1`; at `$.already` equals `false`; at `$.target` equals `null`; at `$.url` equals `null`; at `$.id` matches `/^[0-9a-f]{64}$/`; at `$.uri` matches `/^nostr:note1[02-9ac-hj-np-z]{58}$/`
  - file `published.json` at `$.content` equals `二つ目 👨‍👩‍👧`

### Scenario: a note the relay rejects is exit 4
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --reject "blocked: e2e relay takes no notes"`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr post "届かない"
nstr post "届かない" --json
```

#### Then
- after `nstr post "届かない"`:
  - exit code is `4`
  - stdout is empty
  - stderr equals an exact value
- after `nstr post "届かない" --json`:
  - exit code is `4`
  - stdout at `$.status` equals `4`; at `$.error` equals `no relay completed the operation: ${relay}: publish rejected: blocked: e2e relay takes no notes`
  - file `published.json` does not exist

#### Expected output
_expected stderr:_

```text
error: no relay completed the operation: ${relay}: publish rejected: blocked: e2e relay takes no notes
```

### Scenario: posting without keyFile is exit 1 and sends nothing
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --no-key`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr post x
```

#### Then
- exit code is `1`
- stderr equals an exact value
- file `requests.jsonl` does not exist

#### Expected output
_expected stderr:_

```text
error: posting requires keyFile or bunker in the config
hint: run `nstr --help` for usage
```

### Scenario: a key file others can read is exit 3 and sends nothing
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
chmod 644 cfg/key
nstr post x
```

#### Then
- after `nstr post x`:
  - exit code is `3`
  - stderr equals an exact value
  - file `requests.jsonl` does not exist

#### Expected output
_expected stderr:_

```text
error: key file must be accessible only to its owner; nstr login fixes it
```

### Scenario: dry run prints the draft without config or attachments on disk
#### Given
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Fixture file `cfg/config.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/config.json`:_

```text
invalid config
```

#### When

```shell
nstr post --dry-run "Hello from the terminal" --reply note1reply --quote note1quote --cw spoilers --image missing.png --alt "a cat" --video missing.mp4
nstr post --dry-run "Hello from the terminal"
```

#### Then
- after `nstr post --dry-run "Hello from the terminal" --reply note1reply --quote note1quote --cw spoilers --image missing.png --alt "a cat" --video missing.mp4`:
  - exit code is `0`
  - stdout equals an exact value
  - stderr is empty
- after `nstr post --dry-run "Hello from the terminal"`:
  - exit code is `0`
  - stdout equals an exact value
  - stderr is empty

#### Expected output
_expected stdout:_

```text
dry run: nothing was sent
cw: spoilers
reply to: note1reply
quote: note1quote
file: missing.png, alt: a cat
file: missing.mp4
text:
Hello from the terminal
```

_expected stdout:_

```text
dry run: nothing was sent
text:
Hello from the terminal
```

### Scenario: dry run shows local relay hosts and the public key without a signer
#### Given
- Fixture file `cfg/config.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/config.json`:_

```text
{"publicKey":"76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742","keyFile":"missing-key","relays":["ws://127.0.0.1:1/","ws://127.0.0.1:2/path"]}
```

#### When

```shell
nstr post --dry-run "Hello from the terminal"
```

#### Then
- exit code is `0`
- stdout equals an exact value
- stderr is empty

#### Expected output
_expected stdout:_

```text
dry run: nothing was sent to 127.0.0.1:1, 127.0.0.1:2
as npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8
text:
Hello from the terminal
```

### Scenario: dry run json has the shared draft keys and the older keys with a saved account
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr post --dry-run --json "家族 👨‍👩‍👧 https://example.com/a" --cw 注意 --reply note1reply --quote note1quote --image cat.png --alt "黒猫 🐈‍⬛"
```

#### Then
- exit code is `0`
- stdout at `$.action` equals `post`; at `$.dryRun` equals `true`; at `$.host` equals `null`; at `$.username` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`; at `$.post.text` equals `家族 👨‍👩‍👧 https://example.com/a`; at `$.post.cw` equals `注意`; at `$.post.visibility` equals `null`; at `$.post.replyId` equals `note1reply`; at `$.post.quoteId` equals `note1quote`; at `$.post.files[0].path` equals `cat.png`; at `$.post.files[0].type` equals `image`; at `$.post.files[0].alt` equals `黒猫 🐈‍⬛`; at `$.post.links` equals `[https://example.com/a]`; at `$.characters` equals `26`; at `$.maxCharacters` equals `null`; at `$.text` equals `家族 👨‍👩‍👧 https://example.com/a`; at `$.cw` equals `注意`; at `$.replyId` equals `note1reply`; at `$.quoteId` equals `note1quote`; at `$.files[0]` equals `cat.png`; at `$.alt` equals `[黒猫 🐈‍⬛]`; at `$.relays` equals `[${relay}]`; at `$.user.id` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`; at `$.user.username` equals `npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8`
- stderr is empty
- file `requests.jsonl` does not exist

### Scenario: dry run json without a saved account has a null username
#### Given
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
nstr post --dry-run --json "ひとこと 🐈‍⬛"
```

#### Then
- exit code is `0`
- stdout at `$.action` equals `post`; at `$.dryRun` equals `true`; at `$.host` equals `null`; at `$.username` equals `null`; at `$.post.text` equals `ひとこと 🐈‍⬛`; at `$.post.cw` equals `null`; at `$.post.visibility` equals `null`; at `$.post.replyId` equals `null`; at `$.post.quoteId` equals `null`; at `$.post.files` equals `[]`; at `$.post.links` equals `[]`; at `$.characters` equals `6`; at `$.maxCharacters` equals `null`; at `$.text` equals `ひとこと 🐈‍⬛`; at `$.files` equals `[]`
- stderr is empty
- stdout does not contain `"relays"`, `"user"`

### Scenario: a multi-line note keeps its newline as an argument and from stdin
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR, TZ.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_stdin for `nstr`:_

```text
家族 👨‍👩‍👧
https://example.com/c/
```

_stdin for `nstr`:_

```text
家族 👨‍👩‍👧
https://example.com/c/
```

#### When

```shell
nstr post --dry-run "一行目 ❤️
https://example.com/b/"
nstr post --json "一行目 ❤️
https://example.com/b/"
nstr post --dry-run --json -
nstr post --json -
```

#### Then
- after `nstr post --dry-run "一行目 ❤️
https://example.com/b/"`:
  - exit code is `0`
  - stdout matches `/^dry run: nothing was sent to 127\.0\.0\.1:[0-9]+\nas npub1wmzszgqc4h2r7n2m8ppwg7w50pgrx0jtsef9j35xy3m4gmhdwapqx894z8\ntext:\n一行目 ❤️\nhttps://example\.com/b/\n$/`
  - stderr is empty
- after `nstr post --json "一行目 ❤️
https://example.com/b/"`:
  - exit code is `0`
  - stdout at `$.action` equals `post`; at `$.links` equals `[https://example.com/b/]`
  - file `published.json` at `$.content` equals `"一行目 ❤️\nhttps://example.com/b/"`
- after `nstr post --dry-run --json -`:
  - exit code is `0`
  - stdout at `$.text` equals `"家族 👨\u200d👩\u200d👧\nhttps://example.com/c/"`; at `$.post.links` equals `[https://example.com/c/]`
- after `nstr post --json -`:
  - exit code is `0`
  - stdout at `$.links` equals `[https://example.com/c/]`
  - file `published.json` at `$.content` equals `"家族 👨\u200d👩\u200d👧\nhttps://example.com/c/"`
