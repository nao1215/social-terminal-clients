# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr anonymous reads](#nstr-anonymous-reads): 1 scenario
  - [public reads use explicit local relays without any account](#scenario-public-reads-use-explicit-local-relays-without-any-account)

## nstr anonymous reads
Source: `crates/nostr-terminal-client/e2e/atago/anonymous.atago.yaml`
### Scenario: public reads use explicit local relays without any account
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --parity --pictures --no-key`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_anonymous.py"
```

#### Then
- exit code is `0`
