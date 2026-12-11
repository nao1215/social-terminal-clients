<!-- ALL-CONTRIBUTORS-BADGE:START - Do not remove or modify this section -->
[![All Contributors](https://img.shields.io/badge/all_contributors-2-orange.svg?style=flat-square)](#contributors)
<!-- ALL-CONTRIBUTORS-BADGE:END -->
[![CI](https://github.com/nao1215/social-terminal-clients/actions/workflows/rust.yml/badge.svg)](https://github.com/nao1215/social-terminal-clients/actions/workflows/rust.yml)
[![E2E](https://github.com/nao1215/social-terminal-clients/actions/workflows/e2e.yml/badge.svg)](https://github.com/nao1215/social-terminal-clients/actions/workflows/e2e.yml)
![Coverage](https://raw.githubusercontent.com/nao1215/octocovs-central-repo/main/badges/nao1215/social-terminal-clients/coverage.svg)
[![Gitleaks](https://github.com/nao1215/social-terminal-clients/actions/workflows/gitleaks.yml/badge.svg)](https://github.com/nao1215/social-terminal-clients/actions/workflows/gitleaks.yml)
[![Trivy](https://github.com/nao1215/social-terminal-clients/actions/workflows/trivy.yml/badge.svg)](https://github.com/nao1215/social-terminal-clients/actions/workflows/trivy.yml)
[![cargo-deny](https://github.com/nao1215/social-terminal-clients/actions/workflows/cargo-deny.yml/badge.svg)](https://github.com/nao1215/social-terminal-clients/actions/workflows/cargo-deny.yml)
[![tested with atago](https://img.shields.io/badge/tested%20with-atago-7c3aed?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0iI2ZmZiIgZD0iTTMuNiA0LjIgMTEuOSAxMmwtOC4zIDcuOC0xLjktMi4yTDcuOSAxMiAxLjcgNi40eiIvPjxyZWN0IGZpbGw9IiNmZmYiIHg9IjEyLjYiIHk9IjE3LjIiIHdpZHRoPSI5LjciIGhlaWdodD0iMi44IiByeD0iMS40Ii8%2BPC9zdmc%2B&logoColor=white)](https://github.com/nao1215/atago)
[![measured with himorime](https://img.shields.io/badge/measured%20with-himorime-d9480f?logo=data:image/svg%2Bxml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCI%2BPHBhdGggZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZmZmIiBzdHJva2Utd2lkdGg9IjIuNCIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBkPSJNNC4yIDE4LjVBOSA5IDAgMSAxIDE5LjggMTguNSIvPjxwYXRoIGZpbGw9Im5vbmUiIHN0cm9rZT0iI2ZmZiIgc3Ryb2tlLXdpZHRoPSIyLjQiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIgZD0iTTEyIDE0LjUgMTYuNSA5Ii8%2BPGNpcmNsZSBmaWxsPSIjZmZmIiBjeD0iMTIiIGN5PSIxNC41IiByPSIyLjIiLz48L3N2Zz4=&logoColor=white)](https://github.com/nao1215/himorime)
[![License](https://img.shields.io/github/license/nao1215/social-terminal-clients)](./LICENSE)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/nao1215/social-terminal-clients/badge)](https://scorecard.dev/viewer/?uri=github.com/nao1215/social-terminal-clients)
[![Mentioned in Awesome Nostr](https://awesome.re/mentioned-badge.svg)](https://github.com/aljazceru/awesome-nostr)


# social-terminal-clients

Unofficial [Bluesky](https://bsky.app), [Misskey](https://misskey-hub.net), [Mastodon](https://joinmastodon.org) and [Nostr](https://nostr.com) clients for the terminal: `bsky`, `msky`, `mstdn` and `nstr`. Each opens a full-screen client that draws pictures and videos in the terminal, and has commands for scripts.

<table>
  <tr>
    <th width="50%">bsky (Bluesky)</th>
    <th width="50%">msky (Misskey)</th>
  </tr>
  <tr>
    <td><img src="crates/bluesky-terminal-client/doc/img/demo.gif" width="100%" alt="bsky: the timeline scrolled, a picture full screen, then a thread"></td>
    <td><img src="crates/misskey-terminal-client/doc/img/demo.gif" width="100%" alt="msky: the timeline scrolled, a picture full screen, then a thread"></td>
  </tr>
  <tr>
    <th width="50%">mstdn (Mastodon)</th>
    <th width="50%">nstr (Nostr)</th>
  </tr>
  <tr>
    <td><img src="crates/mastodon-terminal-client/doc/demo/demo.gif" width="100%" alt="mstdn: the timeline scrolled, a picture full screen, then a thread"></td>
    <td><img src="crates/nostr-terminal-client/doc/demo/demo.gif" width="100%" alt="nstr: the timeline scrolled, a picture full screen, then a thread"></td>
  </tr>
</table>

| Client | Crate | Version | Downloads |
|---|---|---|---|
| bsky | `bluesky-terminal-client` | [![bsky on crates.io](https://img.shields.io/crates/v/bluesky-terminal-client?label=crates.io)](https://crates.io/crates/bluesky-terminal-client) | ![bsky downloads from crates.io](https://img.shields.io/crates/d/bluesky-terminal-client?label=crates.io) ![bsky downloads from GitHub](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fnao1215%2Fsocial-terminal-clients%2Fbadges%2Fbsky.json) |
| msky | `misskey-terminal-client` | [![msky on crates.io](https://img.shields.io/crates/v/misskey-terminal-client?label=crates.io)](https://crates.io/crates/misskey-terminal-client) | ![msky downloads from crates.io](https://img.shields.io/crates/d/misskey-terminal-client?label=crates.io) ![msky downloads from GitHub](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fnao1215%2Fsocial-terminal-clients%2Fbadges%2Fmsky.json) |
| mstdn | `mastodon-terminal-client` | [![mstdn on crates.io](https://img.shields.io/crates/v/mastodon-terminal-client?label=crates.io)](https://crates.io/crates/mastodon-terminal-client) | ![mstdn downloads from crates.io](https://img.shields.io/crates/d/mastodon-terminal-client?label=crates.io) ![mstdn downloads from GitHub](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fnao1215%2Fsocial-terminal-clients%2Fbadges%2Fmstdn.json) |
| nstr | `nostr-terminal-client` | [![nstr on crates.io](https://img.shields.io/crates/v/nostr-terminal-client?label=crates.io)](https://crates.io/crates/nostr-terminal-client) | ![nstr downloads from crates.io](https://img.shields.io/crates/d/nostr-terminal-client?label=crates.io) ![nstr downloads from GitHub](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2Fnao1215%2Fsocial-terminal-clients%2Fbadges%2Fnstr.json) |

GitHub download counts include releases from the earlier Bluesky and Misskey repositories.

## Install

```sh
brew install nao1215/tap/bsky nao1215/tap/msky nao1215/tap/mstdn nao1215/tap/nstr
```

```sh
scoop bucket add nao1215 https://github.com/nao1215/scoop-bucket
```

```sh
scoop install bsky msky mstdn nstr
```

```sh
cargo install --locked bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

Other programs can be installed under the same command names, such as a Bluesky CLI written in Go that is also called `bsky`, and the one found first in `PATH` runs. `bsky --version` (and `msky`, `mstdn`, `nstr`) prints only the name and a version number, such as `bsky 1.2.3`; `command -v bsky` shows which file runs.

The [Install](https://nao1215.github.io/social-terminal-clients/install/) page has the community-maintained Arch Linux package (AUR), the release archives for Linux, macOS and Windows and how to verify them.

## Use

Run `bsky`, `msky`, `mstdn` or `nstr` to open the full-screen client; [Log in](https://nao1215.github.io/social-terminal-clients/login/) says what each one asks for. The same programs have commands for scripts:

```console
$ bsky timeline -n 1
Alice Chen @alice.example · 2026-09-23 09:40
Finished the trail before the rain, and earned this. The new burger place by the station is worth the walk.
[1 picture]
♡ 12  ⟳ 3  ↩ 2
at://did:plc:alice/app.bsky.feed.post/t1
```

## Screens

The same keys open the same screens on every client: `space` shows a post's pictures and video, `v` its thread, and `n` the composer, where `ctrl+o` browses pictures to attach. [Full screen](https://nao1215.github.io/social-terminal-clients/full-screen/) lists every key.

| | bsky | msky |
|---|:--:|:--:|
| `space` | ![bsky: two pictures, then a video, full screen](crates/bluesky-terminal-client/doc/img/viewer.gif) | ![msky: four pictures, then a video, full screen](crates/misskey-terminal-client/doc/img/viewer.gif) |
| `v` | ![bsky: a post and its replies](crates/bluesky-terminal-client/doc/img/thread.png) | ![msky: a note and its reply](crates/misskey-terminal-client/doc/img/thread.png) |
| `n` `ctrl+o` | ![bsky: the picture browser of the composer](crates/bluesky-terminal-client/doc/img/compose.png) | ![msky: the picture browser of the composer](crates/misskey-terminal-client/doc/img/compose.png) |
| `+` | ![bsky: several columns side by side](crates/bluesky-terminal-client/doc/img/columns.gif) | ![msky: several columns side by side](crates/misskey-terminal-client/doc/img/columns.gif) |
| `/` | ![bsky: search results](crates/bluesky-terminal-client/doc/img/search.png) | ![msky: search results](crates/misskey-terminal-client/doc/img/search.png) |
| `.` | ![bsky: what can be done to the selected post](crates/bluesky-terminal-client/doc/img/actions.png) | ![msky: what can be done to the selected post](crates/misskey-terminal-client/doc/img/actions.png) |
| Chat tab | ![bsky: direct messages](crates/bluesky-terminal-client/doc/img/chat.png) | ![msky: direct messages](crates/misskey-terminal-client/doc/img/chat.png) |
| `A` | ![bsky: the accounts](crates/bluesky-terminal-client/doc/img/accounts.png) | ![msky: the accounts](crates/misskey-terminal-client/doc/img/accounts.png) |
| `s` | ![bsky: the settings](crates/bluesky-terminal-client/doc/img/settings.png) | ![msky: the settings](crates/misskey-terminal-client/doc/img/settings.png) |

| | mstdn | nstr |
|---|:--:|:--:|
| `space` | ![mstdn: two pictures, then a video, full screen](crates/mastodon-terminal-client/doc/demo/viewer.gif) | ![nstr: two pictures, then a video, full screen](crates/nostr-terminal-client/doc/demo/viewer.gif) |
| `v` | ![mstdn: a post and its reply](crates/mastodon-terminal-client/doc/demo/thread.png) | ![nstr: a note and its reply](crates/nostr-terminal-client/doc/demo/thread.png) |
| `n` `ctrl+o` | ![mstdn: the picture browser of the composer](crates/mastodon-terminal-client/doc/demo/compose.png) | ![nstr: the picture browser of the composer](crates/nostr-terminal-client/doc/demo/compose.png) |

On kitty, the selected post's video plays in the timeline, and `T` picks one of 42 themes:

| Video in the timeline | `T` Bluesky light | `T` Dracula |
|:--:|:--:|:--:|
| ![bsky: the selected post's video playing in the timeline](crates/bluesky-terminal-client/doc/img/timeline-video.gif) | ![bsky in the Bluesky light theme](crates/bluesky-terminal-client/doc/img/theme-bluesky-light.png) | ![bsky in the Dracula theme](crates/bluesky-terminal-client/doc/img/theme-dracula.png) |

| `T` Catppuccin Latte | `T` Tokyo Night | `T` Solarized light |
|:--:|:--:|:--:|
| ![msky in the Catppuccin Latte theme](crates/misskey-terminal-client/doc/img/theme-catppuccin-latte.png) | ![msky in the Tokyo Night theme](crates/misskey-terminal-client/doc/img/theme-tokyo-night.png) | ![msky in the Solarized light theme](crates/misskey-terminal-client/doc/img/theme-solarized-light.png) |

## Documentation

[nao1215.github.io/social-terminal-clients](https://nao1215.github.io/social-terminal-clients/) has the details: [commands](https://nao1215.github.io/social-terminal-clients/commands/), [downloads](https://nao1215.github.io/social-terminal-clients/downloads/), [full-screen keys](https://nao1215.github.io/social-terminal-clients/full-screen/), [environment variables](https://nao1215.github.io/social-terminal-clients/environment/), [tested servers](https://nao1215.github.io/social-terminal-clients/servers/), [other clients](https://nao1215.github.io/social-terminal-clients/comparison/) and [testing](https://nao1215.github.io/social-terminal-clients/testing/).

## Contributing

Each client is a crate in `crates/`, and `crates/terminal-kit` holds the code they share. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks; `just test` runs the unit tests and `just e2e` the end-to-end tests.

## Contributors

People who report bugs, suggest features, send pull requests or package a client ([emoji key](https://allcontributors.org/docs/en/emoji-key)):

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://debimate.jp/"><img src="https://avatars.githubusercontent.com/u/22737008?v=4?s=75" width="75px;" alt="CHIKAMATSU Naohiro"/><br /><sub><b>CHIKAMATSU Naohiro</b></sub></a><br /><a href="https://github.com/nao1215/social-terminal-clients/commits?author=nao1215" title="Code">💻</a> <a href="https://github.com/nao1215/social-terminal-clients/commits?author=nao1215" title="Documentation">📖</a></td>
      <td align="center" valign="top" width="14.28%"><a href="https://rafaeldominiquini.ddns.net/"><img src="https://avatars.githubusercontent.com/u/1180808?v=4?s=75" width="75px;" alt="Rafael Baboni Dominiquini"/><br /><sub><b>Rafael Baboni Dominiquini</b></sub></a><br /><a href="#platform-Dominiquini" title="Packaging/porting to new platform">📦</a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

## License

[MIT](LICENSE). Not made by or affiliated with Bluesky Social PBC, the Misskey project, the Mastodon project or any Nostr relay operator.
