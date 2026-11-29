# atago Behavior Specs
## Summary
1 suite · 9 scenarios
## Contents
- [nstr guided login](#nstr-guided-login): 9 scenarios
  - [interactive CLI derives the public key and refuses pasted secrets without echo](#scenario-interactive-cli-derives-the-public-key-and-refuses-pasted-secrets-without-echo)
  - [interactive bunker CLI asks for a public key and saves without contacting the signer](#scenario-interactive-bunker-cli-asks-for-a-public-key-and-saves-without-contacting-the-signer)
  - [first-run form validates fields derives public and saves with enter on relays](#scenario-first-run-form-validates-fields-derives-public-and-saves-with-enter-on-relays)
  - [Accounts a opens the same form and ctrl+s adds a usable account](#scenario-accounts-a-opens-the-same-form-and-ctrls-adds-a-usable-account)
  - [noninteractive missing values fail and explicit key files derive without prompting](#scenario-noninteractive-missing-values-fail-and-explicit-key-files-derive-without-prompting)
  - [Japanese bunker form edits the public key and never contacts the signer](#scenario-japanese-bunker-form-edits-the-public-key-and-never-contacts-the-signer)
  - [CLI login makes a 0644 key private and reports the change](#scenario-cli-login-makes-a-0644-key-private-and-reports-the-change)
  - [form login makes a 0644 key private and keeps the notice](#scenario-form-login-makes-a-0644-key-private-and-keeps-the-notice)
  - [ctrl+o browses hidden folders and chooses a key file in the form](#scenario-ctrlo-browses-hidden-folders-and-chooses-a-key-file-in-the-form)

## nstr guided login
Source: `crates/nostr-terminal-client/e2e/atago/login.atago.yaml`
### Scenario: interactive CLI derives the public key and refuses pasted secrets without echo
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): nstr login --json
nstr whoami --json
```

#### Then
- after `interactive (pty): nstr login --json`:
  - exit code is `0`
  - file `login/accounts/main.json` at `$.publicKey` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`
- after `nstr whoami --json`:
  - exit code is `0`
  - stdout contains `alice`
  - file `published.json` does not exist

### Scenario: interactive bunker CLI asks for a public key and saves without contacting the signer
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): nstr login remote --relay "${relay}" --json
```

#### Then
- exit code is `0`
- file `published.json` does not exist
- file `login/accounts/remote.json` contains `bunker://`

### Scenario: first-run form validates fields derives public and saves with enter on relays
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `login/active-account` equals exact bytes
- file `login/accounts/main.json` at `$.publicKey` equals `76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742`
- file `published.json` does not exist

### Scenario: Accounts a opens the same form and ctrl+s adds a usable account
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): nstr
nstr --account added whoami --json
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
  - file `cfg/accounts/added.json` exists
- after `nstr --account added whoami --json`:
  - exit code is `0`
  - stdout contains `alice`
  - file `published.json` does not exist

#### Generated artifacts
- `cfg/accounts/added.json`

### Scenario: noninteractive missing values fail and explicit key files derive without prompting
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: LC_ALL, NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr login --json
nstr login file --key-file cfg/key --relay "${relay}" --json
nstr login mismatch --key-file cfg/key --public-key 27f97c0733efea6a7afd71aafa9ca10982982274ced13edcdac65e5b632bb589 --relay "${relay}" --json
nstr login pasted --key-file nsec1never-echo-this --relay "${relay}" --json
```

#### Then
- after `nstr login --json`:
  - exit code is `1`
  - stdout contains `"status":1`
- after `nstr login file --key-file cfg/key --relay "${relay}" --json`:
  - exit code is `0`
  - stdout contains `"name":"file"`
  - file `login/active-account` does not exist
- after `nstr login mismatch --key-file cfg/key --public-key 27f97c0733efea6a7afd71aafa9ca10982982274ced13edcdac65e5b632bb589 --relay "${relay}" --json`:
  - exit code is `3`
  - stdout contains `does not match publicKey`
  - file `login/accounts/mismatch.json` does not exist
- after `nstr login pasted --key-file nsec1never-echo-this --relay "${relay}" --json`:
  - exit code is `1`
  - stdout contains `Save the secret key in a file`, does not contain `nsec1never-echo-this`
  - file `published.json` does not exist

### Scenario: Japanese bunker form edits the public key and never contacts the signer
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with a cleared environment (passing through: PATH, HOME, USERPROFILE, APPDATA, LOCALAPPDATA).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `login/accounts/main.json` contains `bunker://`
- file `published.json` does not exist

### Scenario: CLI login makes a 0644 key private and reports the change
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
python3 -c "from pathlib import Path; Path(\"cfg/key\").chmod(0o644)"
# interactive (pty): nstr login --json
python3 -c "from pathlib import Path; assert Path(\"cfg/key\").stat().st_mode & 0o777 == 0o600"
```

#### Then
- after `interactive (pty): nstr login --json`:
  - exit code is `0`
- after `python3 -c "from pathlib import Path; assert Path(\"cfg/key\").stat().st_mode & 0o777 == 0o600"`:
  - exit code is `0`
  - file `login/accounts/main.json` exists
  - file `requests.jsonl` does not exist

#### Generated artifacts
- `login/accounts/main.json`

### Scenario: form login makes a 0644 key private and keeps the notice
_skipped on Windows_
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
python3 -c "from pathlib import Path; Path(\"cfg/key\").chmod(0o644)"
# interactive (pty): nstr
python3 -c "from pathlib import Path; assert Path(\"cfg/key\").stat().st_mode & 0o777 == 0o600"
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 -c "from pathlib import Path; assert Path(\"cfg/key\").stat().st_mode & 0o777 == 0o600"`:
  - exit code is `0`
  - file `login/accounts/main.json` exists
  - file `published.json` does not exist

#### Generated artifacts
- `login/accounts/main.json`

### Scenario: ctrl+o browses hidden folders and chooses a key file in the form
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
python3 -c "from pathlib import Path; p=Path('browse/.keys'); p.mkdir(parents=True); k=p/'login-key'; k.write_text(Path('cfg/key').read_text(encoding='utf-8'), encoding='utf-8'); k.chmod(0o600)"
# interactive (pty): nstr
python3 -c "import json; from pathlib import Path; c=json.loads(Path('login/accounts/main.json').read_text(encoding='utf-8')); assert Path(c['keyFile']) == Path('browse/.keys/login-key').resolve(); assert c['publicKey'] == '76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742'"
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
- after `python3 -c "import json; from pathlib import Path; c=json.loads(Path('login/accounts/main.json').read_text(encoding='utf-8')); assert Path(c['keyFile']) == Path('browse/.keys/login-key').resolve(); assert c['publicKey'] == '76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742'"`:
  - exit code is `0`
  - file `published.json` does not exist
