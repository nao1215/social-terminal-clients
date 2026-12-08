# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [nstr live arrivals](#nstr-live-arrivals): 1 scenario
  - [usable: background arrivals preserve the list until R](#scenario-usable-background-arrivals-preserve-the-list-until-r)

## nstr live arrivals
Source: `crates/nostr-terminal-client/e2e/compat/znew-posts.atago.yaml`
### Scenario: usable: background arrivals preserve the list until R
#### Given
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): nstr
```

#### Then
- exit code is `0`
