# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [bsky startup input](#bsky-startup-input): 1 scenario
  - [a key typed immediately at startup reaches the login form](#scenario-a-key-typed-immediately-at-startup-reaches-the-login-form)

## bsky startup input
Source: `crates/bluesky-terminal-client/e2e/atago/startup.atago.yaml`
### Scenario: a key typed immediately at startup reaches the login form
#### When

```shell
# interactive (pty): bsky --service http://127.0.0.1:1
```

#### Then
- exit code is `0`
