# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn live arrivals](#mstdn-live-arrivals): 1 scenario
  - [usable: background arrivals preserve the list until R](#scenario-usable-background-arrivals-preserve-the-list-until-r)

## mstdn live arrivals
Source: `crates/mastodon-terminal-client/e2e/compat/znew-posts.atago.yaml`
### Scenario: usable: background arrivals preserve the list until R
#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
