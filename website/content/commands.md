---
title: Commands
description: The commands of bsky, msky, mstdn and nstr for scripts, with shared names and options, JSON output, paging, search filters and exit codes.
toc: true
---

## Shared names and options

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

## Threads and downloads

`thread POST -n N` (or `--limit N`) prints at most N replies in all four clients, with 20 as the default and a minimum of 1. Ancestors and the requested post are retained and do not count toward N. The server can return fewer replies, and each protocol has its own ancestry and depth bounds. The limit also applies to Bluesky's `--raw` reply tree.

`download POST --info -o DIR` saves attachments and a JSON sidecar named `<author>-<post id>.json` in all four clients. The sidecar contains `uri`, `url`, `author`, `createdAt`, `text` and `links` for the attachment owner. Identical metadata reuses the existing file; different content gets a numbered filename. Misskey renotes and quoted attachments keep the original attachment owner's name and metadata.

For Nostr, `nstr --relay URL note ID` and `nstr note ID --relay URL` read from the specified relay. This placement rule also applies to `search`, `author`, `thread` and `download`. Repeated overrides on both sides are combined in command-line order and replace saved or default reading relays. Other subcommands reject a top-level `--relay` with a usage error. To save login relays, put them after `login`. Without a subcommand, the override applies to the full-screen client.

## JSON

`bsky`, `msky`, `mstdn` and `nstr` accept `--json` and print the same post keys, so one `jq` filter works with all four:

```console
$ msky timeline -n 2 --json | jq -r '[.user.name, .files[0].type] | @tsv'
Alice Chen	image
Ken	video
```

Every post has `id`, `url`, `uri`, `createdAt`, `user` (`id`, `username`, `host`, `name`), `text`, `cw`, `likeCount`, `repostCount`, `repliesCount`, `files`, `replyId`, `quoteId` and `repostOf`. A client adds keys of its own after them, and a count Nostr does not keep is `null`.

## Posting

`bsky post`, `msky post`, `mstdn post` and `nstr post` accept `--dry-run` to show what would be posted without sending it:

```console
$ mstdn post --dry-run 'Hello from the terminal'
dry run: nothing was sent to 127.0.0.1:40777
as @sora@127.0.0.1:40777, public
text (23 of 500 characters):
Hello from the terminal
```

## Which client has which command

| Command | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| `timeline`, `notifications`, `search`, `author`, `thread`, `profile`, `whoami`, `post`, `download` | Yes | Yes | Yes | Yes |
| `like`, `repost`, `follow`, `mute`, `delete`, `report`, `chat`, and `unlike`, `unrepost`, `unfollow`, `unmute` | Yes | Yes | Yes | Yes |
| `likes`, `reposts`, `followers`, `follows`, `mutes` (msky: `reactions` and `renotes` for the first two) | Yes | Yes | Yes | Yes |
| `block`, `unblock`, `blocks` | Yes | Yes | Yes | Names for `mute`, `unmute`, `mutes`: Nostr has one list |
| `login`, `logout`, `accounts` | Yes | Yes | Yes | Yes |
| Only in this client | `feed`, `lists`, `list`, `app-passwords` | `note`, `servers` | `status`, `bookmark`, `bookmarks`, `favourites`, `lists`, `list` | `note`, `upload`, `profile-update`, `dm-relays` |

## Paging

`bsky`, `msky`, `mstdn` and `nstr` let you continue reading with `--cursor TOKEN`. When another page may follow, they print `next: --cursor TOKEN` to stderr, including with `--json`; stdout remains posts or JSON lines. Repeat the same command and filters with that token. Bluesky supports this on search, author, timeline, feed, notifications, followers and follows; Misskey on search (including `--accounts`), author, timeline, notifications, followers and follows; Mastodon on search, author, timeline, notifications and list reads; Nostr on search, author and timeline. Mastodon's `--max-id` and Nostr's `--before` remain aliases. For a Mastodon text or account search, the token is the number of results to skip. Nostr also accepts an exclusive RFC 3339 time with `--before`; copy emitted tokens intact because events sharing a second can require IDs in the token. Bluesky timelines stop after at most 20 fetched pages and provide a cursor to continue.

For msky, the cursor is an exclusive note or notification ID, a follow-relation ID for followers and follows, or an offset for `search --accounts`. Full pages print the next cursor on stderr; keep the token unchanged when continuing. For example, run `msky search '#rust' -n 5 --json`, then repeat it with `--cursor TOKEN` from stderr.

## Threads

`bsky thread POST`, `msky thread NOTE`, `mstdn thread STATUS` and `nstr thread ID` read a post with its ancestors and replies. In the full-screen client, `v` opens the selected post's thread. `nstr thread -n N` limits replies and reads at most 32 ancestors; use each command's `--help` for its accepted identifiers.

## Search and filters

| Client | Search |
|---|---|
| bsky | `bsky search QUERY` searches posts with a login; `--accounts` searches accounts, including without a login |
| msky | `msky search QUERY` searches notes; a single `#tag` searches hashtags in both the CLI and full-screen search; `--accounts` searches accounts, with a login on misskey.io |
| mstdn | `mstdn search QUERY` searches posts with a login; without one, it reads a hashtag's posts; `--accounts` searches accounts |
| nstr | `nstr search QUERY` searches hashtags on any relay; text search needs a relay that advertises NIP-50; `--accounts` searches profiles there, including without a login |

Use repeatable `--exclude-author` on search, timeline and feed/list reads to omit selected authors for that invocation while continuing to fill `--limit`. Bluesky accepts handles or DIDs, Mastodon accepts acct names with or without a leading `@` and with or without the local domain, and Nostr accepts npub or hex keys. These options do not change your mute list.

`bsky search rust --sort latest --since 2026-01-01 --until 2026-12-01 --lang en --author alice.example --tag rust --tag cli` sends these conditions to Bluesky. Dates must be ISO 8601 calendar dates or datetimes with a timezone, such as `2026-01-01T09:00:00+09:00`. Add `--media` for pictures or `--video` for videos; these filter after fetching and read further pages to collect `--limit` matching posts or reach the end.

## Without a login

Without a login, `mstdn search` reads only a hashtag's posts, because Mastodon's full-text search finds nothing for a visitor. `nstr search` finds hashtags on any relay and text only on relays that offer NIP-50. When no relay completes a text search and at least one lacks NIP-50, both interfaces show a hint, including when another relay has a network failure. With no saved account, Esc on nstr’s first login form opens a visitor view: `/` searches, `v` opens a post’s thread, Enter opens its author, and `A` then `a` returns to login. Use `nstr --relay URL` to override the visitor’s default relays. `nstr post` sends a note to each configured relay and succeeds when one of them accepts it.

## Labels and link cards

Bluesky shows active post and author moderation labels as `[label]` in text output and as a deduplicated `labels` list plus `authorLabels` in JSON. Content labels (`sexual`, `nudity`, `porn`, `graphic-media`) populate `cw`; the full-screen list and thread show a translated warning badge while keeping posts and media visible. Link cards retain their title, description and URI in JSON `link`, including when `text` is empty; text output prints the title and URL.

## Exit status

The exit status is 0 on success, 1 for a usage error, 2 for a terminal error, 3 for a local file error and 4 for a network or server error. msky, mstdn and nstr exit with 5 when the server or relay does not offer the feature.
