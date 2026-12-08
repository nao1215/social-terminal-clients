# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr CLI parity](#nstr-cli-parity): 1 scenario
  - [relay before and after a read command override saved relays](#scenario-relay-before-and-after-a-read-command-override-saved-relays)

## nstr CLI parity
Source: `crates/nostr-terminal-client/e2e/atago/cli-parity.atago.yaml`
### Scenario: relay before and after a read command override saved relays
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Fixture file `saved/config.json` is created.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `saved/config.json`:_

```text
{"publicKey":"76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742", "relays":["ws://127.0.0.1:1"]}
```

#### When

```shell
nstr --relay ${relay} note 99570b44a0c1be6d814417bb5c02abec44d32c4c25fac68a11a304a98ed53662 --json
nstr note 99570b44a0c1be6d814417bb5c02abec44d32c4c25fac68a11a304a98ed53662 --relay ${relay} --json
nstr --relay ${relay} accounts --json
```

#### Then
- after `nstr --relay ${relay} note 99570b44a0c1be6d814417bb5c02abec44d32c4c25fac68a11a304a98ed53662 --json`:
  - exit code is `0`
  - stdout at `$.text` equals `はじめての投稿 🐈‍⬛`
- after `nstr note 99570b44a0c1be6d814417bb5c02abec44d32c4c25fac68a11a304a98ed53662 --relay ${relay} --json`:
  - exit code is `0`
  - stdout at `$.text` equals `はじめての投稿 🐈‍⬛`
- after `nstr --relay ${relay} accounts --json`:
  - exit code is `1`
  - stdout at `$.status` equals `1`
  - stderr contains `--relay cannot be used with this command`
