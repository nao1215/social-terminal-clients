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

With Cargo (Rust 1.90 or later):

```sh
cargo install --locked bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

With cargo-binstall, which fetches a release binary:

```sh
cargo binstall bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

The [releases page](https://github.com/nao1215/social-terminal-clients/releases) has archives for Linux, macOS and Windows, named like `mstdn-v0.16.0-x86_64-unknown-linux-gnu.tar.gz`, and `mstdn-v0.16.0-THIRD_PARTY_LICENSES.html` with the license texts of the crates in each binary.

<details>
<summary>Verifying a release</summary>

Run these in the directory with the downloaded files, here for v0.16.0 and the mstdn Linux archive:

```sh
sha256sum --ignore-missing --check checksums.txt
```

```sh
cosign verify-blob --bundle checksums.txt.sigstore.json --certificate-identity "https://github.com/nao1215/social-terminal-clients/.github/workflows/release.yml@refs/tags/v0.16.0" --certificate-oidc-issuer https://token.actions.githubusercontent.com checksums.txt
```

```sh
slsa-verifier verify-artifact mstdn-v0.16.0-x86_64-unknown-linux-gnu.tar.gz --provenance-path v0.16.0.intoto.jsonl --source-uri github.com/nao1215/social-terminal-clients --source-tag v0.16.0
```

```sh
gh attestation verify mstdn-v0.16.0-x86_64-unknown-linux-gnu.tar.gz --repo nao1215/social-terminal-clients
```

</details>

## Log in

Run a client without a command to open the full-screen client.

| Client | Logs in with | Without a login |
|---|---|---|
| bsky | `bsky login`, the first start, or `A` then `a` in the client: your handle and an [app password](https://bsky.app/settings/app-passwords) | Public authors, profiles, notes, threads, downloads and account search; Esc on the first login form opens the visitor view |
| msky | `msky login`, the first start, or `A` then `a` in the client: MiAuth in the browser | `esc` opens Local, falling back to Global when Local is disabled |
| mstdn | `mstdn login`, or `A` then `a` in the client: the server name, then OAuth in the browser | `mstdn` reads the local and federated timelines |
| nstr | `nstr login`, the first start, or `A` then `a` in the client: an account name, your key file (or a NIP-46 bunker URI and your public key, or only your npub to read) and relays | Search, author, note, thread and download; use `--relay URL` to choose relays |

bsky uses `https://public.api.bsky.app` without a saved account (`BSKY_PUBLIC_API` overrides it). `author`, `profile HANDLE`, `note`, `thread`, `download` and `search --accounts` support visitors. Public post search is unavailable: log in or read an author or thread instead. In the visitor view, `/` searches accounts, Enter opens a profile, `v` opens a thread, and `A` then `a` opens login. Private tabs explain how to log in. `post` still writes a post and requires an account.

nstr can search, read an author, note or thread, and download attachments without an account. These commands default to `wss://relay.damus.io` and `wss://nos.lol`; when an account exists they use its relays. Repeat `--relay URL` to override either list for one command (1–16 URLs, `wss://` or `ws://` on localhost). Text search requires the relay to advertise NIP-50, and when none completes the search and at least one lacks NIP-50 the error's hint says to pass one with `--relay`; saved accounts keep their separate `searchRelays` unless `--relay` is supplied. Author identifiers accept npub, hex or nprofile. The timeline, notifications and account actions still require login. nstr checks the ID and signature of every event it reads.

For an account, choose one to sixteen relays. If you already use Nostr, export the secret key (nsec) from your app; if not, create an account in a Nostr app first. Save the nsec as one line in a file. Login makes the file private on Unix; ctrl+o in the login form browses for it.

When `--host` or `MSKY_HOST` is supplied, msky's login screen preselects that server and fetches the public server list only when requested with `s`. A single `#tag` searches hashtags in its CLI and full-screen search. Its search, author, timeline, notifications, followers and follows commands accept `--cursor`; full pages print the next cursor on stderr. Downloads use author-prefixed filenames, reuse identical bytes, and report `existing` in JSON.

All four keep several accounts. `-a` picks one for a run (`-a alice.example` for bsky, `-a @alice@host` for msky and mstdn, `-a NAME` for nstr), and `A` switches in the full-screen client.

## Commands

`bsky download POST...`, `mstdn download STATUS`, and `nstr download NOTE` save attachments as `<author>-<post id>-<n>.<ext>`, starting at 1. Names use portable ASCII: Bluesky uses the handle and record key, Mastodon uses the account (`@` becomes `_`) and status ID, and Nostr uses the first 12 characters of the npub and first 12 hex characters of the event ID. Identical bytes reuse the existing path; different content uses `stem-2.ext`, `stem-3.ext`, and so on. Text output prints paths; `--json` includes `existing: true` for reused files.

Use `-o DIR` to choose a folder and `--info` to save `<author>-<post id>.json` with the URI/URL, author, creation time and text. `bsky author` and `mstdn author` accept `--download`, `-o`, `--filter video` and `--info`; Bluesky also accepts a directory directly after `--download`. `bsky download -` reads one post URL or URI per stdin line and can be combined with post arguments.

Bluesky downloads original pictures and video blobs from the author's PDS, resolving `did:plc` or `did:web`. If the original cannot be retrieved, it falls back to CDN pictures or the highest-bandwidth HLS variant as `.ts`. The full-screen `d` key saves all attachments of the selected post in these three clients, with the same naming and reuse policy and no info file; Bluesky's viewer saves the displayed attachment. Bluesky JSON files carry the blob MIME type when available, and Mastodon derives it from the attachment kind and URL extension.

Bluesky tries the original blob first, then HLS variants in descending bandwidth order, using resolution to break ties. HLS playlists and segments retry HTTP 429, 500, 502, 503, 504, timeouts and connection resets up to three attempts, waiting 0.5 and 1 second. A failed or oversized variant falls back to the next lower quality. CLI fallback notices go to stderr in text and JSON modes; JSON includes `variant` (resolution, or bandwidth when no resolution is listed; null for original blobs and direct media playlists). The full-screen client shows the same fallback notice. Failures identify the post, file number, variant and failed segment without exposing signed segment URLs.

The default Bluesky download limit is 200 MB per file (1 MB = 1,048,576 bytes), including the original blob and joined HLS segments. `bsky download POST --max-size 500` and `bsky author ACTOR --download --max-size 500` change it for that command; values must be integers from 1 to 4096. The full-screen `d` uses 200 MB and suggests `bsky download --max-size MB` when a larger file cannot be saved.

Bluesky shows active post and author moderation labels as `[label]` in text output and as a deduplicated `labels` list plus `authorLabels` in JSON. Content labels (`sexual`, `nudity`, `porn`, `graphic-media`) populate `cw`; the full-screen list and thread show a translated warning badge while keeping posts and media visible. Link cards retain their title, description and URI in JSON `link`, including when `text` is empty; text output prints the title and URL.


Bluesky, Mastodon and Nostr translate the footer help hint, picture capability description and Shift-selection guidance into the selected screen language.

The four clients share command names and options: `-n` sets how many to print (20 by default), `--json` prints one JSON object per line, and `--help` lists the rest. These outputs come from each client's `doc/demo-server.py`, which serves made-up posts on 127.0.0.1.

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
[2 pictures]
nostr:note195yw75u7m5q0ntetxhsgj9j96anch8myyfqxe2qte04wwcydkegqafnfjl

Yuna npub13vg35wzt3jcj3syrczz5yydycvhx8jhcqgnq0ydm43xc30f72m7s2a2gvq · 2026-11-28 09:59
The animation loop, shared under the same public key on every relay.
An independent artist can keep an audience when a relay closes.
[1 video]
nostr:note15xqucfx0e80vhpfg75da26hq60n6jh0sz0v89x2h44zn6agdg45ssqzfc8
```

`--json` prints the same keys on every client, so one `jq` filter works with all four:

```console
$ msky timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Alice Chen	image
Ken	video
```

Every post has `id`, `url`, `uri`, `createdAt`, `user` (`id`, `username`, `host`, `name`), `text`, `cw`, `likeCount`, `repostCount`, `repliesCount`, `files`, `replyId`, `quoteId` and `repostOf`. A client adds keys of its own after them, and a count Nostr does not keep is `null`.

`--dry-run` shows what would be posted and sends nothing:

```console
$ mstdn post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:40777
as @sora@127.0.0.1:40777, public
text (23 of 500 characters):
Hello from the terminal
```

| Command | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| `timeline`, `notifications`, `search`, `author`, `thread`, `profile`, `whoami`, `post`, `download` | Yes | Yes | Yes | Yes |
| `like`, `repost`, `follow`, `mute`, `delete`, `report`, `chat`, and `unlike`, `unrepost`, `unfollow`, `unmute` | Yes | Yes | Yes | Yes |
| `likes`, `reposts`, `followers`, `follows`, `mutes` (msky: `reactions` and `renotes` for the first two) | Yes | Yes | Yes | Yes |
| `block`, `unblock`, `blocks` | Yes | Yes | Yes | Names for `mute`, `unmute`, `mutes`: Nostr has one list |
| `login`, `logout`, `accounts` | Yes | Yes | Yes | Yes |
| Only in this client | `feed`, `lists`, `list`, `app-passwords` | `note`, `servers` | `status`, `bookmark`, `bookmarks`, `favourites`, `lists`, `list` | `note`, `upload`, `profile-update`, `dm-relays` |

`bsky`, `mstdn` and `nstr` let you continue reading with `--cursor TOKEN`. When another page may follow, they print `next: --cursor TOKEN` to stderr, including with `--json`; stdout remains posts or JSON lines. Repeat the same command and filters with that token. Bluesky supports this on search, author, timeline, feed, notifications, followers and follows; Mastodon on author, timeline, hashtag search, notifications and list reads; Nostr on search, author and timeline. Mastodon's `--max-id` and Nostr's `--before` remain aliases. Nostr also accepts an exclusive RFC 3339 time with `--before`; copy emitted tokens intact because events sharing a second can require IDs in the token. Bluesky timelines stop after at most 20 fetched pages and provide a cursor to continue.

Use repeatable `--exclude-author` on search, timeline and feed/list reads to omit selected authors for that invocation while continuing to fill `--limit`. Bluesky accepts handles or DIDs, Mastodon accepts acct names with or without a leading `@` and with or without the local domain, and Nostr accepts npub or hex keys. These options do not change your mute list.

`bsky search rust --sort latest --since 2026-01-01 --until 2026-12-01 --lang en --author alice.example --tag rust --tag cli` sends these conditions to Bluesky. Dates must be ISO 8601 calendar dates or datetimes with a timezone, such as `2026-01-01T09:00:00+09:00`. Add `--media` for pictures or `--video` for videos; these filter after fetching and read further pages to collect `--limit` matching posts or reach the end.

`download` saves a post's pictures and video where `d` does in the full-screen client. For nstr this is the platform `Downloads/nstr` folder (usually `~/Downloads/nstr`); `download -o DIR` chooses another folder, and full-screen confirmations show the saved filenames and folder. Without a login, `mstdn search` reads only a hashtag's posts, because Mastodon's full-text search finds nothing for a visitor. `nstr search` finds hashtags on any relay and text only on relays that offer NIP-50. When no relay completes a text search and at least one lacks NIP-50, both interfaces show a hint, including when another relay has a network failure. With no saved account, Esc on nstr’s first login form opens a visitor view: `/` searches, `v` opens a post’s thread, Enter opens its author, and `A` then `a` returns to login. Use `nstr --relay URL` to override the visitor’s default relays. `nstr post` sends a note to each configured relay and succeeds when one of them accepts it.

The exit status is 0 on success, 1 for a usage error, 2 for a terminal error, 3 for a local file error and 4 for a network or server error. msky, mstdn and nstr exit with 5 when the server or relay does not offer the feature.

## Full-screen client

The same keys open the same screens on every client: `space` shows a post's pictures and video, `v` its thread, and `n` the composer, where `ctrl+o` browses pictures to attach. `?` lists every key, and `.` lists what can be done to the selected post.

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

| Pictures with | Terminals |
|---|---|
| kitty graphics | kitty, Ghostty |
| sixel | foot, mlterm, Windows Terminal 1.22+ |
| iTerm2 images | iTerm2, WezTerm |

Other terminals get text. On kitty, the selected post's video plays in the timeline without sound; the settings turn that off, as does `BSKY_INLINE_VIDEO=0`, `MSKY_INLINE_VIDEO=0`, `MSTDN_INLINE_VIDEO=0` or `NSTR_INLINE_VIDEO=0`.

CLI usage errors point to the failing subcommand’s help and retain suggestions for mistyped subcommands. In mstdn, `--host` or `MSTDN_HOST` also prefills the editable login server field opened with `A` then `a`.

All four have the same 42 themes, columns, notifications and direct messages, show a count of new posts that `R` loads, and remove location data from the photos and videos they post. msky's chat needs a server that offers Misskey's chat API (misskey.io does not). bsky speaks nine languages; msky, mstdn and nstr speak English and 日本語.

These keys do the same in all four: `+` `x` add and remove a column, `j` `k` move, `R` or `F5` load new posts, `v` `space` open the thread or the pictures and video, `/` searches, `A` `T` `s` open accounts, themes and settings, and `?` `q` help and quit. The mouse wheel scrolls, and a click selects, opens, or switches tab or column. These differ:

| Key | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| `1` … | `1` to `4`: Timeline, Notifications, Profile, Chat | `1` to `6`: Home, Local, Global, Notifications, Profile, Chat | `1` to `6`: Home, Local, Federated, Notifications, Profile, Chat | `1` to `4`: Home, Notifications, Profile, Chat |
| `n` `r` `Q` | Post, reply, quote | Note, reply, quote | Post, reply, quote (Mastodon 4.5+) | Note, reply, quote |
| `l` | Like | React ❤ | Favourite | React `+` |
| `e` | Edit your profile (on it) | Choose a reaction; edit your profile (on it) | Edit your profile (on it) | Choose a reaction; edit your profile (on it) |
| `b` `f` | Repost, follow | Renote, follow | Boost, follow | Repost, follow |
| `M` `B` `D` | Mute, block, delete your post | Mute, block, delete your note | Mute, block, delete your post | Mute, block, delete your note |
| `!` | No | Report | Report | Report |
| `w` | No | Show a content warning's text | Show a content warning's text | Show a content warning's text |
| `d` `o` `c` | `d` save (in the viewer), `o` open, `c` copy the link | Save files, open in the browser, copy the address | Save files, open in the browser, copy the address | `d` save files, `c` copy the `nostr:nevent1...` identifier |
| `m` | Message the profile shown | Message the profile shown | Message the profile shown | Choose whom to message |

## Environment

| Meaning | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| Account or server for this run | `BSKY_ACCOUNT` (also `-a`) | `MSKY_HOST` (also `--host`) | `MSTDN_HOST` (also `--host`) | `-a` only |
| Access token in place of the saved login, for CI | No | `MSKY_TOKEN`, with `MSKY_HOST` | `MSTDN_TOKEN`, with `MSTDN_HOST` | No |
| Config folder | `BSKY_CONFIG_DIR` | `MSKY_CONFIG_DIR` | `MSTDN_CONFIG_DIR` | `NSTR_CONFIG_DIR` |
| Picture cache; `off` for none | `BSKY_CACHE_DIR` | `MSKY_CACHE_DIR` | `MSTDN_CACHE_DIR` | No cache |
| Where files are saved | `BSKY_DOWNLOAD_DIR` | `MSKY_DOWNLOAD_DIR` | `MSTDN_DOWNLOAD_DIR` | Platform `Downloads/nstr` folder |
| `kitty`, `sixel` or `iterm2` | `BSKY_GRAPHICS` | `MSKY_GRAPHICS` | `MSTDN_GRAPHICS` | `NSTR_GRAPHICS` |
| Timeline video; `0` off, `1` on | `BSKY_INLINE_VIDEO` | `MSKY_INLINE_VIDEO` | `MSTDN_INLINE_VIDEO` | `NSTR_INLINE_VIDEO` |
| Program that opens links | `BSKY_BROWSER` | `MSKY_BROWSER` | `MSTDN_BROWSER` | System default |

bsky also reads `BSKY_PUBLIC_API` (visitor AppView), `BSKY_SERVICE` (the PDS to log in to, also `--service`), `BSKY_VIDEO_SERVICE` and `BSKY_LINK_CARDS=off`. `LANG` picks the language unless the settings choose one (mstdn and nstr read `LC_ALL` and `LC_MESSAGES` first), and `NO_COLOR` turns color off.

## Compatible servers

Each test starts a server or relay in Docker on 127.0.0.1, from the project's release image or release tag, and runs the client against it with [atago](https://github.com/nao1215/atago). No test touches a public server.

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

The PDS has no AppView, so bsky's tests there cover login, posts, deletion, image uploads and the records of replies, likes, reposts and profiles, but not timelines or search. The [compatibility record](doc/compat.md) lists what passed on each server. All four clients also run against mock servers in every pull request; those check screens, requests and files, not how a real server answers.

## Other terminal clients

From their READMEs and source, November 2026. "Not stated" means their documents do not say. mattn/bsky installs a command also named `bsky`.

| | bsky | [tuisky](https://github.com/sugyan/tuisky) | [mattn/bsky](https://github.com/mattn/bsky) |
|---|---|---|---|
| Interface | Full screen, and commands | Full screen | Commands |
| Pictures and videos | Drawn in the terminal | Links to the browser | Not shown |
| Notifications | Yes | No | Yes |
| Direct messages | Yes | No | Yes |
| JSON output | Every command | No | Most commands |

| | msky | [misskey-cli](https://github.com/mikuta0407/misskey-cli) | [Misskey-TUI](https://github.com/yulog/misskey-tui) |
|---|---|---|---|
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | Marked as attached | Not shown |
| Notifications | Yes | No | No |
| Direct messages | On servers with the chat API | No | No |
| JSON output | Every command | No | Not applicable |

| | mstdn | [toot](https://github.com/ihabunek/toot) | [mastui](https://github.com/kimusan/mastui) |
|---|---|---|---|
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | In an external viewer | Pictures drawn in the terminal |
| Notifications | Yes | Yes | Mentions |
| Direct messages | Yes | Yes | Yes |
| JSON output | Every command | Yes | Not stated |

| | nstr | [algia](https://github.com/mattn/algia) | [nostui](https://github.com/akiomik/nostui) |
|---|---|---|---|
| Interface | Full screen, and commands | Commands | Full screen |
| Pictures and videos | Drawn in the terminal | Not stated | Not stated |
| Notifications | Yes | Not stated | Mentions |
| Direct messages | Yes (NIP-17) | Yes (NIP-17 and NIP-04) | Not stated |
| JSON output | Every command | Yes | No |

## Testing

| Technique | What it checks | Clients |
|---|---|---|
| Unit tests | Functions against cases written by hand | All four |
| Property-based tests | Text wrapping and cutting with any emoji and width | All four |
| End-to-end tests ([atago](https://github.com/nao1215/atago)) | The release binary's screens, pictures, requests and files on Linux, macOS and Windows | All four |
| Fuzzing | Malformed videos, posts, web pages and protocol messages | All four |
| Mutation tests | Code the tests run without checking its result | All four |
| Benchmarks ([himorime](https://github.com/nao1215/himorime)) | Start-up time, command time and memory | All four |

## Contributing

Each client is a crate in `crates/`, and `crates/terminal-kit` holds the code they share. [CONTRIBUTING.md](CONTRIBUTING.md) lists the checks. The unit tests of every crate:

```sh
just test
```

The end-to-end tests of every client, which need atago:

```sh
just e2e
```

## Contributors

People who report bugs, suggest features, send pull requests or package a client ([emoji key](https://allcontributors.org/docs/en/emoji-key)):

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

[MIT](LICENSE). Not made by or affiliated with Bluesky Social PBC, the Misskey project, the Mastodon project or any Nostr relay operator.
