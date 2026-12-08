# atago Behavior Specs
## Summary
1 suite · 2 scenarios
## Contents
- [nstr continuation](#nstr-continuation): 2 scenarios
  - [continuation and exclusion keep disjoint pages and count printed posts](#scenario-continuation-and-exclusion-keep-disjoint-pages-and-count-printed-posts)
  - [continuation keeps every event at a shared timestamp and accepts npub exclusions](#scenario-continuation-keeps-every-event-at-a-shared-timestamp-and-accepts-npub-exclusions)

## nstr continuation
Source: `crates/nostr-terminal-client/e2e/atago/continuation.atago.yaml`
### Scenario: continuation and exclusion keep disjoint pages and count printed posts
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py"`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_continuation.py"
```

#### Then
- exit code is `0`

### Scenario: continuation keeps every event at a shared timestamp and accepts npub exclusions
#### Given
- Background service `relay` is started: `python3 "${specdir}/testdata/relay.py" --continuation-fixtures`.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
python3 "${specdir}/testdata/check_continuation.py" --ties
```

#### Then
- exit code is `0`
