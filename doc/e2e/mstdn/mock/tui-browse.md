# atago Behavior Specs
## Summary
1 suite · 5 scenarios
## Contents
- [mstdn search and profiles](#mstdn-search-and-profiles): 5 scenarios
  - [search posts and accounts and open profiles with enter and 5](#scenario-search-posts-and-accounts-and-open-profiles-with-enter-and-5)
  - [visitors search hashtags and refuse account and full text searches](#scenario-visitors-search-hashtags-and-refuse-account-and-full-text-searches)
  - [o opens the selected address with the configured browser and c copies OSC 52](#scenario-o-opens-the-selected-address-with-the-configured-browser-and-c-copies-osc-52)
  - [a 503 during refresh leaves the existing list visible with the error](#scenario-a-503-during-refresh-leaves-the-existing-list-visible-with-the-error)
  - [an unreachable server during refresh keeps the list and displays the network error](#scenario-an-unreachable-server-during-refresh-keeps-the-list-and-displays-the-network-error)

## mstdn search and profiles
Source: `crates/mastodon-terminal-client/e2e/atago/tui-browse.atago.yaml`

Secrets declared: `e2e-fake-stage2-browse`.
### Scenario: search posts and accounts and open profiles with enter and 5
#### Given
- Stub HTTP server `api` serves 7 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/settings.json` is created.
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service":"${api.url}","userId":"7","username":"me","token":"e2e-fake-stage2-browse","scopes":["read","write"]}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
- mock `api` received `/api/v2/search` exactly 2 time(s)
- mock `api` received `/api/v1/accounts/verify_credentials` exactly 1 time(s)
- mock `api` received `/api/v1/accounts/2/statuses` exactly 4 time(s)

### Scenario: visitors search hashtags and refuse account and full text searches
#### Given
- Stub HTTP server `api` serves 3 canned route(s) at `${api.url}` and records every request (#24).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### When

```shell
# interactive (pty): mstdn --host ${api.url}
```

#### Then
- exit code is `0`
- mock `api` received `/api/v2/search` exactly 0 time(s)
- mock `api` received `/api/v1/timelines/tag/rust` exactly 1 time(s)

### Scenario: o opens the selected address with the configured browser and c copies OSC 52
#### Given
- Stub HTTP server `api` serves 6 canned route(s) at `${api.url}` and records every request (#24).
- Fixture file `cfg/accounts/127.0.0.1_${api.port}.json` is created.
- Fixture file `cfg/accounts.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/accounts/127.0.0.1_${api.port}.json`:_

```text
{"service": "${api.url}", "userId": "7", "username": "me", "token": "e2e-stage3-fake", "scopes": ["read", "write"]}
```

_Fixture `cfg/accounts.json`:_

```text
{"current":"127.0.0.1:${api.port}"}
```

#### When

```shell
python3 "${specdir}/../../../../scripts/e2e/browser_stub.py" record
# capture ${browser} from file browser-path.txt
# interactive (pty): mstdn
```

#### Then
- after `python3 "${specdir}/../../../../scripts/e2e/browser_stub.py" record`:
  - exit code is `0`
- after `interactive (pty): mstdn`:
  - exit code is `0`
  - stdout contains `]52;c;aHR0cDovLzEyNy4wLjAuMTo5L0Bib2IvY29weS1maXh0dXJl`
  - file `opened.txt` equals exact bytes

### Scenario: a 503 during refresh leaves the existing list visible with the error
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py" --arrivals mstdn`.
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
- file `requests.jsonl` contains `/api/v1/timelines/home` at least 2 times

### Scenario: an unreachable server during refresh keeps the list and displays the network error
#### Given
- Background service `api` is started: `python3 "${specdir}/../../../../scripts/e2e/account_server.py" --arrivals mstdn`.
- Fixture file `cfg/settings.json` is created.
- The command runs with an isolated home under `${workdir}/.atago-home` (HOME and the XDG directories, or APPDATA, redirected; the inherited DBUS_SESSION_BUS_ADDRESS withheld).

#### Inputs
_Fixture `cfg/settings.json`:_

```text
{"checkNewPosts":false}
```

#### When

```shell
# interactive (pty): mstdn
```

#### Then
- exit code is `0`
