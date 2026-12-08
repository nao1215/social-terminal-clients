# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [nstr metadata avatars](#nstr-metadata-avatars): 2 scenarios
  - [HTTPS kind-0 pictures appear across lists and failed avatars preserve notes](#scenario-https-kind-0-pictures-appear-across-lists-and-failed-avatars-preserve-notes)
  - [HTTPS avatars never follow metadata redirects](#scenario-https-avatars-never-follow-metadata-redirects)

## nstr metadata avatars
Source: `crates/nostr-terminal-client/e2e/atago/avatars.atago.yaml`
### Scenario: HTTPS kind-0 pictures appear across lists and failed avatars preserve notes
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --avatars`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
python3 "${specdir}/testdata/check_avatars.py"
```

#### Then
- after `interactive (pty): nstr`:
  - exit code is `0`
  - file `images.jsonl` contains `"/bob.png"`
- after `python3 "${specdir}/testdata/check_avatars.py"`:
  - exit code is `0`

### Scenario: HTTPS avatars never follow metadata redirects
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --avatars --avatar-failure redirect`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
- file `images.jsonl` contains `"/redirect.png"`
- file `images.jsonl` does not contain `"/forbidden.png"`
