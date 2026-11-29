# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky startup keys](#bsky-startup-keys): 1 scenario
  - [text typed immediately at startup reaches the login form](#scenario-text-typed-immediately-at-startup-reaches-the-login-form)

## bsky startup keys
Source: `crates/bluesky-terminal-client/e2e/atago/startup-keys.atago.yaml`
### Scenario: text typed immediately at startup reaches the login form
_skipped on Windows_
#### When

```shell
# interactive (pty): bsky --service http://127.0.0.1:1
```

#### Then
- exit code is `0`
- the step changed exactly created nothing, modified nothing, deleted nothing
