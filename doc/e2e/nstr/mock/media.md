# atago Behavior Specs
## Summary
1 suite · 5 scenarios
## Contents
- [nstr Blossom media](#nstr-blossom-media): 5 scenarios
  - [stripped uploads imeta downloads stdin dry run and declined confirmation](#scenario-stripped-uploads-imeta-downloads-stdin-dry-run-and-declined-confirmation)
  - [ctrl+x removes an attachment and publishes text without uploading](#scenario-ctrlx-removes-an-attachment-and-publishes-text-without-uploading)
  - [d saves the selected note pictures without publishing](#scenario-d-saves-the-selected-note-pictures-without-publishing)
  - [download into an unwritable directory exits 3 without a partial file](#scenario-download-into-an-unwritable-directory-exits-3-without-a-partial-file)
  - [terminal without graphics explains how to save or open pictures](#scenario-terminal-without-graphics-explains-how-to-save-or-open-pictures)

## nstr Blossom media
Source: `crates/nostr-terminal-client/e2e/atago/media.atago.yaml`
### Scenario: stripped uploads imeta downloads stdin dry run and declined confirmation
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_media.py" setup
nstr upload private.png --alt "fixture alt" --json
nstr post attached --image private.png --alt "fixture alt" --json
python3 "${specdir}/testdata/check_media.py" verify
nstr download 0000000000000000000000000000000000000000000000000000000000000000 --json
python3 -c "import time; time.sleep(1.1)"
nstr post video --video "${specdir}/../../../terminal-kit/src/media/testdata/clip.mp4" --alt "fixture clip" --json
# interactive (pty): nstr
# interactive (pty): nstr
python3 "${specdir}/testdata/check_media.py" tui
```

#### Then
- after `python3 "${specdir}/testdata/check_media.py" setup`:
  - exit code is `0`
- after `nstr upload private.png --alt "fixture alt" --json`:
  - exit code is `0`
  - stdout contains `imeta`
- after `nstr post attached --image private.png --alt "fixture alt" --json`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_media.py" verify`:
  - exit code is `0`
  - stdout contains `uploads downloads and no-send boundaries verified`
- after `nstr download 0000000000000000000000000000000000000000000000000000000000000000 --json`:
  - exit code is `5`
- after `nstr post video --video "${specdir}/../../../terminal-kit/src/media/testdata/clip.mp4" --alt "fixture clip" --json`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_media.py" tui`:
  - exit code is `0`
  - stdout contains `browser post and profile uploads verified`

### Scenario: ctrl+x removes an attachment and publishes text without uploading
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity`.
- Fixture file `media/photo.png` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `upload-auth.json` does not exist
- file `upload.bin` does not exist
- file `published.json` at `$.kind` equals `1`; at `$.content` equals `text without attachment`; at `$.tags` equals `[]`
- file `uploads.jsonl` is empty

### Scenario: d saves the selected note pictures without publishing
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --pictures --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_tui.py" download-name
# capture ${note} from stdout
# interactive (pty): nstr
python3 "${specdir}/testdata/check_tui.py" download
```

#### Then
- after `python3 "${specdir}/testdata/check_tui.py" download-name`:
  - exit code is `0`
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 "${specdir}/testdata/check_tui.py" download`:
  - exit code is `0`
  - dir `Downloads/nstr` has 2 entries
  - file `Downloads/nstr/${note}-1.png` is byte-identical to `Downloads/nstr/${note}-2.png`
  - image `Downloads/nstr/${note}-1.png` width 32, height 32

#### Generated artifacts
- `Downloads/nstr/${note}-1.png`

### Scenario: download into an unwritable directory exits 3 without a partial file
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --pictures --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LANG, LC_ALL, MSKY_SERVERS_URL, NSTR_CACHE_DIR, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 -c "import json; from pathlib import Path; notes=json.loads(Path('seed.json').read_bytes()); print(next(e['id'] for e in notes if e['content'].startswith('local picture'))); p=Path('locked'); p.mkdir(); p.chmod(0o555)"
# capture ${note} from stdout
nstr download ${note} --output locked
python3 -c "from pathlib import Path; Path('locked').chmod(0o755)"
```

#### Then
- after `python3 -c "import json; from pathlib import Path; notes=json.loads(Path('seed.json').read_bytes()); print(next(e['id'] for e in notes if e['content'].startswith('local picture'))); p=Path('locked'); p.mkdir(); p.chmod(0o555)"`:
  - exit code is `0`
- after `nstr download ${note} --output locked`:
  - exit code is `3`
  - stderr contains `error:`, `Permission denied`
  - dir `locked` has 0 entries
- after `python3 -c "from pathlib import Path; Path('locked').chmod(0o755)"`:
  - exit code is `0`

### Scenario: terminal without graphics explains how to save or open pictures
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --pictures`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
