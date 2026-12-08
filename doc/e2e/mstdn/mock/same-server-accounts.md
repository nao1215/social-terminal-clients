# atago Behavior Specs
## Summary
1 suite · 1 scenario
## Contents
- [mstdn same server accounts](#mstdn-same-server-accounts): 1 scenario
  - [two logins on one server remain selectable in commands and the TUI](#scenario-two-logins-on-one-server-remain-selectable-in-commands-and-the-tui)

## mstdn same server accounts
Source: `crates/mastodon-terminal-client/e2e/atago/same-server-accounts.atago.yaml`
### Scenario: two logins on one server remain selectable in commands and the TUI
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py"`.
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- Environment variables are set: LC_ALL, MSTDN_CACHE_DIR, MSTDN_CONFIG_DIR, MSTDN_TOKEN.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_stdin for `mstdn`:_

```text
alice
```

_stdin for `mstdn`:_

```text
bob
```

#### When

```shell
mstdn login --oob --host ${api}
mstdn login --oob --host ${api}
mstdn accounts
python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice whoami --json
python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn bob whoami --json
mstdn whoami --json
python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice accounts --use
# interactive (pty): mstdn
mstdn whoami --json
python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice logout
mstdn accounts
mstdn whoami --json
mstdn logout
mstdn accounts
```

#### Then
- after `mstdn login --oob --host ${api}`:
  - exit code is `0`
  - stdout contains `logged in as @alice@127.0.0.1:`
- after `mstdn login --oob --host ${api}`:
  - exit code is `0`
  - stdout contains `logged in as @bob@127.0.0.1:`
- after `mstdn accounts`:
  - exit code is `0`
  - stdout contains `@alice@127.0.0.1:`, `* @bob@127.0.0.1:`
- after `python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice whoami --json`:
  - exit code is `0`
  - stdout at `$.username` equals `alice`
- after `python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn bob whoami --json`:
  - exit code is `0`
  - stdout at `$.username` equals `bob`
- after `mstdn whoami --json`:
  - exit code is `0`
  - stdout at `$.username` equals `bob`
- after `python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice accounts --use`:
  - exit code is `0`
  - stdout contains `* @alice@127.0.0.1:`
- after `interactive (pty): mstdn`:
  - exit code is `0`
- after `mstdn whoami --json`:
  - exit code is `0`
  - stdout at `$.username` equals `bob`
- after `python3 "${specdir}/../../../../scripts/e2e/select_account.py" mstdn alice logout`:
  - exit code is `0`
  - stdout contains `logged out @alice@127.0.0.1:`
- after `mstdn accounts`:
  - exit code is `0`
  - stdout contains `* @bob@127.0.0.1:`, does not contain `@alice@`
- after `mstdn whoami --json`:
  - exit code is `0`
  - stdout at `$.username` equals `bob`
- after `mstdn logout`:
  - exit code is `0`
  - stdout contains `logged out @bob@127.0.0.1:`
- after `mstdn accounts`:
  - exit code is `0`
  - stdout contains `not logged in`
