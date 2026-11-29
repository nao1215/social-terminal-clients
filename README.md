<!-- ALL-CONTRIBUTORS-BADGE:START - Do not remove or modify this section -->
[![All Contributors](https://img.shields.io/badge/all_contributors-1-orange.svg?style=flat-square)](#contributors)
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

With Homebrew:

```sh
brew install nao1215/tap/bsky nao1215/tap/msky nao1215/tap/mstdn nao1215/tap/nstr
```

With Cargo:

```sh
cargo install --locked bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

With cargo-binstall, which fetches a release binary:

```sh
cargo binstall bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

The binaries of bsky, msky, mstdn and nstr for Linux, macOS and Windows share one tag, such as `v0.16.0`, on the [releases page](https://github.com/nao1215/social-terminal-clients/releases). Archives are named `<client>-v0.16.0-<target>.tar.gz` or `<client>-v0.16.0-<target>.zip`. Each release carries the license texts of the crates its binaries contain in `<client>-v0.16.0-THIRD_PARTY_LICENSES.html`. Building needs Rust 1.90 or later.

<details>
<summary>Verifying a release</summary>

A release carries `checksums.txt`, a cosign signature of it and SLSA provenance, and each archive has a GitHub build attestation (bsky from 0.13.0 on). Run each line in the directory with the downloaded files. `<tag>` is the release, for example `v0.16.0`, `<archive>` is the file you downloaded, and `<workflow>` is `release.yml` for all four clients.

```sh
sha256sum --ignore-missing --check checksums.txt
```

```sh
cosign verify-blob --bundle checksums.txt.sigstore.json --certificate-identity "https://github.com/nao1215/social-terminal-clients/.github/workflows/<workflow>@refs/tags/<tag>" --certificate-oidc-issuer https://token.actions.githubusercontent.com checksums.txt
```

`<provenance>` is the release's `.intoto.jsonl` file, `v0.16.0.intoto.jsonl` for all four clients in v0.16.0.

```sh
slsa-verifier verify-artifact <archive> --provenance-path <provenance> --source-uri github.com/nao1215/social-terminal-clients --source-tag <tag>
```

```sh
gh attestation verify <archive> --repo nao1215/social-terminal-clients
```

</details>

## Use

Run the client without a command to open the full-screen client. Each one logs in its own way, and none of them sees your password:

| Client | Logs in with | Without a login |
|---|---|---|
| bsky | `bsky login`, or the first start: your handle and an [app password](https://bsky.app/settings/app-passwords) | Nothing; bsky needs an account |
| msky | `msky login`, or the first start: MiAuth in the browser | `esc` on the login screen reads a server's local and global timelines |
| mstdn | `mstdn login`: OAuth in the browser | `mstdn` reads the local and federated timelines |
| nstr | `nstr login NAME --public-key KEY --relay URL --key-file PATH` (or `--bunker URI`), or a `config.json` you write | Nothing; nstr needs a public key and relays |

nstr has no default relay: you choose one to sixteen. It checks the ID and signature of every event it reads. The key file is yours to create (`chmod 600` on Unix); nstr opens it to sign and to read encrypted direct messages, and with a NIP-46 bunker it asks the bunker for both and does not need the key file.

bsky and nstr keep several accounts. msky and mstdn keep several accounts per server, selected with `-a @user@host`, `accounts --use @user@host` or the accounts screen (`A`).

`?` lists every key and `.` lists what the keys do to the selected post.

| Pictures with | Terminals |
|---|---|
| kitty graphics | kitty, Ghostty |
| sixel | foot, mlterm, Windows Terminal 1.22+ |
| iTerm2 images | iTerm2, WezTerm |

Other terminals get text. On kitty, all four play the selected post's video in the timeline without sound; each client's settings turn it off, and so does `BSKY_INLINE_VIDEO=0`, `MSKY_INLINE_VIDEO=0`, `MSTDN_INLINE_VIDEO=0` or `NSTR_INLINE_VIDEO=0`.

All four have the same 42 themes, columns, notifications and direct messages, and remove location data from the photos and videos they post. msky's chat needs a server that offers Misskey's chat API (misskey.io does not). msky, mstdn and nstr fold content warnings until `w`; msky and mstdn draw custom emoji on terminals with graphics and keep their shortcodes elsewhere. bsky speaks nine languages, and msky, mstdn and nstr speak English and 日本語.

## Screens

The same keys open the same screens on every client: `space` shows a post's pictures and video, `v` its thread, and `n` the composer, where `ctrl+o` browses pictures to attach. Every screen shows made-up posts from each client's `doc/demo-server.py`.

| | bsky | msky |
|---|:--:|:--:|
| `space` | ![bsky: two pictures, then a video, full screen](crates/bluesky-terminal-client/doc/img/viewer.gif) | ![msky: four pictures, then a video, full screen](crates/misskey-terminal-client/doc/img/viewer.gif) |
| `v` | ![bsky: a post and its replies](crates/bluesky-terminal-client/doc/img/thread.png) | ![msky: a note and its reply](crates/misskey-terminal-client/doc/img/thread.png) |
| `n` `ctrl+o` | ![bsky: the picture browser of the composer](crates/bluesky-terminal-client/doc/img/compose.png) | ![msky: the picture browser of the composer](crates/misskey-terminal-client/doc/img/compose.png) |

| | mstdn | nstr |
|---|:--:|:--:|
| `space` | ![mstdn: two pictures, then a video, full screen](crates/mastodon-terminal-client/doc/demo/viewer.gif) | ![nstr: two pictures, then a video, full screen](crates/nostr-terminal-client/doc/demo/viewer.gif) |
| `v` | ![mstdn: a post and its reply](crates/mastodon-terminal-client/doc/demo/thread.png) | ![nstr: a note and its reply](crates/nostr-terminal-client/doc/demo/thread.png) |
| `n` `ctrl+o` | ![mstdn: the picture browser of the composer](crates/mastodon-terminal-client/doc/demo/compose.png) | ![nstr: the picture browser of the composer](crates/nostr-terminal-client/doc/demo/compose.png) |

## Keys

| Key | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| `1` … | `1` to `4`: Timeline, Chat, Notifications, Profile | `1` to `6`: Home, Local, Global, Notifications, Profile, Chat | `1` to `6`: Home, Local, Federated, Notifications, Profile, Chat | `1` to `4`: Home, Notifications, Profile, Chat |
| `+` `x` | Add a column, remove one | Add a column, remove one | Add a column, remove one | Add a column, remove one |
| `j` `k` | Move | Move | Move | Move |
| Mouse | Wheel scrolls, click selects or opens, click a tab or column to switch | Wheel scrolls, click selects or opens, click a tab or column to switch | Wheel scrolls, click selects or opens, click a tab or column to switch | Wheel scrolls, click selects or opens, click a tab or column to switch |
| `R` `F5` | Load new posts or refresh | Load new posts or refresh | Load new posts or refresh | Load new posts or refresh |
| `n` `r` `Q` | Post, reply, quote | Note, reply, quote | Post, reply, quote (Mastodon 4.5+) | Note, reply, quote |
| `l` | Like | React ❤ | Favourite | React `+` |
| `e` | Edit your profile (on it) | Choose a reaction; edit your profile (on it) | Edit your profile (on it) | Choose a reaction; edit your profile (on it) |
| `b` `f` | Repost, follow | Renote, follow | Boost, follow | Repost, follow |
| `M` `B` `D` | Mute, block, delete your post | Mute, block, delete your note | Mute, block, delete your post | Mute, block, delete your note |
| `!` | | Report | Report | Report |
| `v` `space` | Thread, pictures or video | Thread, pictures or video | Thread, pictures or video | Thread, pictures or video |
| `w` | | Content warning | Content warning | Content warning |
| `d` `o` `c` | `d` in the viewer: save; `o`: link | Save files, open in the browser, copy the address | Save files, open in the browser, copy the address | `d` save files, `c` copy the `nostr:nevent1...` identifier |
| `/` `m` | Search box, message the profile shown | Search box, message the profile shown | Search box, message the profile shown | Search box, choose whom to message |
| `A` `T` `s` | Accounts, themes, settings | Accounts, themes, settings | Accounts, themes, settings | Accounts, themes, settings |
| `?` `q` | Help, quit | Help, quit | Help, quit | Help, quit |

## Commands

The four clients share command names and options. `-n` sets how many to print (20 by default), `--json` prints one JSON object per line, and `--help` lists the rest. msky and mstdn take `--host` for the server; bsky and nstr take `-a` for a saved account. The output below comes from each client's `doc/demo-server.py`, which serves made-up posts on 127.0.0.1.

```console
$ bsky timeline -n 2
Alice Chen @alice.example · 2026-09-23 09:40
Finished the trail before the rain, and earned this. The new burger place by the station is worth the walk.
[1 picture]
♡ 12  ⟳ 3  ↩ 2
at://did:plc:alice/app.bsky.feed.post/t1

Bob Tanaka @bob.example · 2026-09-23 08:15
Rust 1.98 is out. The new lint caught two bugs in my parser before lunch.
♡ 30  ⟳ 8  ↩ 5
at://did:plc:bob/app.bsky.feed.post/t2
```

```console
$ msky timeline -n 2
Alice Chen @alice · 2026-11-27 09:20
Aquarium day 🐟 The tarpon are huge up close.
And a sea lion pup was born this summer!
[4 pictures]
🐟 14  :todo: 9  ✨ 5
♡ 28  ⟳ 4  ↩ 1
http://127.0.0.1:35011/notes/n2

Ken @ken · 2026-11-27 09:12
My dungeon crawler is playable 🎮 The Brass Warden goes down in four turns
Shield Rush! 🛡️
[1 video]
🔥 31  ❤️ 18  👏🏽 6
♡ 55  ⟳ 9  ↩ 2
http://127.0.0.1:35011/notes/n1
```

```console
$ mstdn timeline -n 2
Inez @inez@protocols.example · 2026-11-28 09:46
Inspecting an ISO 8583 message in the terminal. Bitmap fields are easier to review side by side. #CLI #Protocols
[1 picture]
♡ 17  ⟳ 4  ↩ 0
http://127.0.0.1:40777/@inez@protocols.example/106

Inez @inez@protocols.example · 2026-11-28 09:45
A short iso8583tool walkthrough: decode the message before debugging the transport. #ISO8583
[1 video]
♡ 17  ⟳ 4  ↩ 0
http://127.0.0.1:40777/@inez@protocols.example/105
```

```console
$ nstr timeline -n 2
Yuna npub13vg35wzt3jcj3syrczz5yydycvhx8jhcqgnq0ydm43xc30f72m7s2a2gvq · 2026-11-28 10:00
An animated scene for the people who collect small animations.
NIP-05: yuna@atelier.example
Thanks for the 21 and 100 sat zaps on the previous sketch.
[1 picture]
nostr:note1s85m8dvpgkuy0ep8l66ylz2r3pew90rllugralg0dp5a8mh8fnrs8h4vrm

Yuna npub13vg35wzt3jcj3syrczz5yydycvhx8jhcqgnq0ydm43xc30f72m7s2a2gvq · 2026-11-28 09:59
The animation loop, shared under the same public key on every relay.
An independent artist can keep an audience when a relay closes.
[1 video]
nostr:note1xzqx5sy3yekwr3zkda87jssncw7crgmymmt9thd9pujhjj7c39zsnc4z86
```

`--json` prints the same keys on every client, so one `jq` line works with all four:

```console
$ bsky timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Alice Chen	image
Bob Tanaka	
```

```console
$ msky timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Alice Chen	image
Ken	video
```

```console
$ mstdn timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Inez	image
Inez	video
```

```console
$ nstr timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Yuna	image
Yuna	video
```

`--dry-run` shows what would be posted and sends nothing:

```console
$ bsky post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:33639
as @river.example
text (23 of 300 characters):
Hello from the terminal
```

```console
$ msky post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:35011
as @river@127.0.0.1:35011, public
text:
Hello from the terminal
no preview: the text has no link Misskey previews
```

```console
$ mstdn post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:40777
as @sora@127.0.0.1:40777, public
text (23 of 500 characters):
Hello from the terminal
```

```console
$ nstr post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:36219
as npub1hc7u3lm3saust5xunndzrtd20u9h5xxhqh6fstsjh4ne7grxwp9qh6zf7d
text:
Hello from the terminal
```

Every post has `id`, `url`, `uri`, `createdAt`, `user` (`id`, `username`, `host`, `name`), `text`, `cw`, `likeCount`, `repostCount`, `repliesCount`, `files`, `replyId`, `quoteId` and `repostOf`; a client adds keys of its own after them, and a count Nostr does not keep is `null`. This shape is what this repository's main branch prints. Of the released versions, mstdn 0.1.0 and nstr 0.1.0 print it, bsky 0.15.0 prints the server's own objects (`--raw` on main), and msky 0.1.1 prints its older shape.

| Command | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| `timeline`, `notifications`, `search`, `author`, `thread`, `profile`, `whoami`, `post`, `download` | Yes | Yes | Yes | Yes |
| `like`, `repost`, `follow`, `mute`, `delete`, `report`, `chat`, and `unlike`, `unrepost`, `unfollow`, `unmute` | Yes | Yes | Yes | Yes |
| `likes`, `reposts`, `followers`, `follows`, `mutes` (msky: `reactions` and `renotes` for the first two) | Yes | Yes | Yes | Yes |
| `block`, `unblock`, `blocks` | Yes | Yes | Yes | Names for `mute`, `unmute`, `mutes`: Nostr has one list |
| `login`, `logout`, `accounts` | Yes | Yes | Yes | Yes |
| Only in this client | `feed`, `lists`, `list`, `app-passwords` | `note`, `servers` | `status`, `bookmark`, `bookmarks`, `favourites`, `lists`, `list` | `note`, `upload`, `profile-update`, `dm-relays` |

`download` saves a post's pictures and video where `d` does in the full-screen client. msky and mstdn take an access token in `MSKY_TOKEN` and `MSTDN_TOKEN` for posting from CI. Without a login, `mstdn search` reads only a hashtag's posts, since Mastodon's full-text search finds nothing for a visitor. `nstr search` finds hashtags on any relay and text only on relays that offer NIP-50. `nstr post` sends a note once to each configured relay and succeeds when one of them accepts it.

## Environment

| Meaning | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| Account or server for this run | `BSKY_ACCOUNT` (also `-a`) | `MSKY_HOST` (also `--host`) | `MSTDN_HOST` (also `--host`) | `-a` |
| Access token in place of the saved login | | `MSKY_TOKEN`, on `MSKY_HOST` only | `MSTDN_TOKEN`, on `MSTDN_HOST` only | |
| Config folder | `BSKY_CONFIG_DIR` | `MSKY_CONFIG_DIR` | `MSTDN_CONFIG_DIR` | `NSTR_CONFIG_DIR` |
| Picture cache; `off` for none | `BSKY_CACHE_DIR` | `MSKY_CACHE_DIR` | `MSTDN_CACHE_DIR` | |
| Where files are saved | `BSKY_DOWNLOAD_DIR` | `MSKY_DOWNLOAD_DIR` | `MSTDN_DOWNLOAD_DIR` | `downloads/` in the config folder |
| `kitty`, `sixel` or `iterm2` | `BSKY_GRAPHICS` | `MSKY_GRAPHICS` | `MSTDN_GRAPHICS` | `NSTR_GRAPHICS` |
| Timeline video; `0` off, `1` on | `BSKY_INLINE_VIDEO` | `MSKY_INLINE_VIDEO` | `MSTDN_INLINE_VIDEO` | `NSTR_INLINE_VIDEO` |
| Program that opens links | `BSKY_BROWSER` | `MSKY_BROWSER` | `MSTDN_BROWSER` | |
| PDS to log in to (also `--service`) | `BSKY_SERVICE` | | | |
| Video upload service | `BSKY_VIDEO_SERVICE` | | | |
| `off` for posts without a link card | `BSKY_LINK_CARDS` | | | |

`LANG` picks the language unless one is chosen in the settings (mstdn and nstr read `LC_ALL` and `LC_MESSAGES` before it), and `NO_COLOR` turns color off.

## Compatible servers

Each test starts a server or relay in Docker on 127.0.0.1, from the project's own release image or release tag, and runs the client against it with [atago](https://github.com/nao1215/atago). No test touches a public server.

| Client | Server | Image or source | Where it runs |
|---|---|---|---|
| bsky | Bluesky PDS 0.4.55 | `ghcr.io/bluesky-social/pds:0.4.55` | Nightly CI and affected pull requests |
| mstdn | Mastodon 4.5.0 | `ghcr.io/mastodon/mastodon:v4.5.0` | Nightly CI |
| mstdn | GoToSocial 0.19.0 | `superseriousbusiness/gotosocial:0.19.0` | Nightly CI and every pull request |
| mstdn | Pleroma 2.11.0 | `git.pleroma.social/pleroma/pleroma:v2.11.0` | Nightly CI |
| mstdn | Akkoma 3.20.0 | Built from Akkoma's CI image | Nightly CI |
| msky | Misskey 2025.12.0 | `misskey/misskey:2025.12.0` | Nightly CI |
| msky | Sharkey 2025.4.3 | `registry.activitypub.software/transfem-org/sharkey:2025.4.3` | Nightly CI |
| nstr | strfry 1.0.1 | Built from the `1.0.1` tag | Nightly CI and every pull request |
| nstr | nostr-rs-relay 0.10.0 | Built from the `0.10.0` tag | Nightly CI and every pull request |

bsky tests login, posting, deletion and image uploads against the official PDS, with repository API checks for replies, likes, reposts, profiles and own records; AppView features are not tested. All four clients are also tested against mock servers that atago starts for each scenario; these check screens, requests and files, but not how a real server answers. The [compatibility record](doc/compat.md) lists what passed on each server and the known limits, and the [E2E scenario index](doc/e2e/) separates the mock suites from the server suites.

## Other terminal clients

From their READMEs and source, November 2026. "Not stated" means their documents do not say. mattn/bsky installs a command also named `bsky`.

| | bsky | [tuisky](https://github.com/sugyan/tuisky) | [mattn/bsky](https://github.com/mattn/bsky) |
|---|---|---|---|
| Written in | Rust | Rust | Go |
| Interface | Full screen, and commands | Full screen | Commands |
| Pictures and videos | Drawn in the terminal | Links to the browser | Not shown |
| Timeline refreshes by itself | Shows a count of new posts | Yes | `stream` command |
| Notifications | Yes | No | Yes |
| Direct messages | Yes | No | Yes |
| Several accounts | Yes | Yes | Yes |
| Key bindings | Fixed | Set in a TOML file | Not applicable |
| JSON output | Every command | No | Most commands |

| | msky | [misskey-cli](https://github.com/mikuta0407/misskey-cli) | [Misskey-TUI](https://github.com/yulog/misskey-tui) |
|---|---|---|---|
| Written in | Rust | Go | Go |
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | Marked as attached | Not shown |
| Timeline refreshes by itself | Shows a count of new posts | Yes, by streaming | Not stated |
| Notifications | Yes | No | No |
| Direct messages | On servers with the chat API | No | No |
| Several accounts | Yes | Yes | No |
| Key bindings | Fixed | Not applicable | Not stated |
| JSON output | Every command | No | Not applicable |

| | mstdn | [toot](https://github.com/ihabunek/toot) | [mastui](https://github.com/kimusan/mastui) |
|---|---|---|---|
| Written in | Rust | Python | Python |
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | In an external viewer | Pictures drawn in the terminal |
| Timeline refreshes by itself | Shows a count of new posts | Not stated | Yes |
| Notifications | Yes | Yes | Mentions |
| Direct messages | Yes | Yes | Yes |
| Several accounts | Yes | Yes | Yes |
| Key bindings | Fixed | Not stated | Set in a keymap editor |
| JSON output | Every command | Yes | Not stated |

| | nstr | [algia](https://github.com/mattn/algia) | [nostui](https://github.com/akiomik/nostui) |
|---|---|---|---|
| Written in | Rust | Go | Rust |
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | Not stated | Not stated |
| Timeline refreshes by itself | Shows a count of new posts | `stream` command | Yes |
| Notifications | Yes | Not stated | Mentions |
| Direct messages | Yes (NIP-17) | Yes (NIP-17 and NIP-04) | Not stated |
| Several accounts | Yes | Yes | Not stated |
| Key bindings | Fixed | Not applicable | Set in a config file |
| JSON output | Every command | Yes | No |

## Testing

| Technique | Bug class caught here | Clients |
|---|---|---|
| Unit tests | Wrong answers for the cases someone wrote down | All four |
| Property-based tests | Split emoji, lines wider than the column, and text nobody listed | All four |
| End-to-end tests ([atago](https://github.com/nao1215/atago)) | Wrong screens, pictures, requests and files from the real binary on Linux, macOS and Windows | All four |
| Fuzzing | Panics and wrong answers on malformed videos, posts, web pages and protocol messages | All four |
| Mutation tests | Lines the tests run but whose answer no test checks | All four |
| Benchmarks ([himorime](https://github.com/nao1215/himorime)) | Slower start-up and commands slipping in unnoticed | All four |

## Contributing

Each client is a crate in `crates/`, and `crates/terminal-kit` holds the terminal code they share.

```sh
just test         # unit tests of every crate
just e2e          # end-to-end tests of every client (atago)
just e2e-mstdn    # one client's (also e2e-bsky, e2e-msky, e2e-nstr; nstr's needs python3)
```

See [CONTRIBUTING.md](CONTRIBUTING.md).

## Contributors

Everyone who reports a bug, suggests a feature, sends a pull request, or packages a client is listed here ([emoji key](https://allcontributors.org/docs/en/emoji-key)).

<!-- ALL-CONTRIBUTORS-LIST:START - Do not remove or modify this section -->
<!-- prettier-ignore-start -->
<!-- markdownlint-disable -->
<table>
  <tbody>
    <tr>
      <td align="center" valign="top" width="14.28%"><a href="https://debimate.jp/"><img src="https://avatars.githubusercontent.com/u/22737008?v=4?s=75" width="75px;" alt="CHIKAMATSU Naohiro"/><br /><sub><b>CHIKAMATSU Naohiro</b></sub></a><br /><a href="https://github.com/nao1215/social-terminal-clients/commits?author=nao1215" title="Code">💻</a> <a href="https://github.com/nao1215/social-terminal-clients/commits?author=nao1215" title="Documentation">📖</a></td>
    </tr>
  </tbody>
</table>

<!-- markdownlint-restore -->
<!-- prettier-ignore-end -->

<!-- ALL-CONTRIBUTORS-LIST:END -->

## License

[MIT](LICENSE). Not made by or affiliated with Bluesky Social PBC, the Misskey project or the Mastodon project.
