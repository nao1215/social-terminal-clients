# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [nstr search capability](#nstr-search-capability): 2 scenarios
  - [missing search configuration and unadvertised NIP-50 are unsupported with a hint while hashtags work](#scenario-missing-search-configuration-and-unadvertised-nip-50-are-unsupported-with-a-hint-while-hashtags-work)
  - [mixed transport and NIP-50 failures still explain text search](#scenario-mixed-transport-and-nip-50-failures-still-explain-text-search)

## nstr search capability
Source: `crates/nostr-terminal-client/e2e/atago/search.atago.yaml`
### Scenario: missing search configuration and unadvertised NIP-50 are unsupported with a hint while hashtags work
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr search words --json
python3 -c 'import json,pathlib; p=pathlib.Path("cfg/config.json"); c=json.loads(p.read_text()); c["searchRelays"]=c["relays"]; p.write_text(json.dumps(c))'
nstr search words --json
nstr search words --relay ${relay} --json
nstr search "#absent" -n 1 --json
```

#### Then
- after `nstr search words --json`:
  - exit code is `5`
  - stdout at `$.status` equals `5`
  - stderr contains `unsupported: NIP-50 search`, `nstr search TEXT --relay URL`
  - stdout at `$.hint` matches `/searchRelays/`
  - stderr contains `hint: text search needs a relay that supports NIP-50`
- after `python3 -c 'import json,pathlib; p=pathlib.Path("cfg/config.json"); c=json.loads(p.read_text()); c["searchRelays"]=c["relays"]; p.write_text(json.dumps(c))'`:
  - exit code is `0`
- after `nstr search words --json`:
  - exit code is `5`
  - stdout at `$.status` equals `5`
  - stderr contains `not advertised`
  - stdout at `$.hint` matches `/--relay URL/`
  - stderr contains `set searchRelays in config.json`
- after `nstr search words --relay ${relay} --json`:
  - exit code is `5`
  - stdout at `$.hint` matches `/--relay URL/`
  - stderr contains `hint: text search needs a relay that supports NIP-50, such as wss://search.nos.today; pass one with --relay URL, or search a #hashtag`
- after `nstr search "#absent" -n 1 --json`:
  - exit code is `0`
  - stdout is empty

### Scenario: mixed transport and NIP-50 failures still explain text search
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- Environment variables are set: NSTR_CONFIG_DIR.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME/XDG or APPDATA redirected).

#### When

```shell
nstr search rust --relay ${relay} --relay ws://127.0.0.1:1 --json
```

#### Then
- exit code is `4`
- stdout at `$.hint` matches `/NIP-50/`
- stderr contains `not advertised`
