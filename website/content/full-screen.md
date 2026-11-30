---
title: Full screen
description: The screens and keys of the full-screen client of bsky, msky, mstdn and nstr, the terminals that draw pictures, and themes.
---

The same keys open the same screens on every client: `space` shows a post's pictures and video, `v` its thread, and `n` the composer, where `ctrl+o` browses pictures to attach. `?` lists every key, and `.` lists what can be done to the selected post.

| | bsky | msky |
|---|:--:|:--:|
| `space` | ![bsky: two pictures, then a video, full screen](/img/bsky/viewer.gif) | ![msky: four pictures, then a video, full screen](/img/msky/viewer.gif) |
| `v` | ![bsky: a post and its replies](/img/bsky/thread.png) | ![msky: a note and its reply](/img/msky/thread.png) |
| `n` `ctrl+o` | ![bsky: the picture browser of the composer](/img/bsky/compose.png) | ![msky: the picture browser of the composer](/img/msky/compose.png) |

| | mstdn | nstr |
|---|:--:|:--:|
| `space` | ![mstdn: two pictures, then a video, full screen](/img/mstdn/viewer.gif) | ![nstr: two pictures, then a video, full screen](/img/nstr/viewer.gif) |
| `v` | ![mstdn: a post and its reply](/img/mstdn/thread.png) | ![nstr: a note and its reply](/img/nstr/thread.png) |
| `n` `ctrl+o` | ![mstdn: the picture browser of the composer](/img/mstdn/compose.png) | ![nstr: the picture browser of the composer](/img/nstr/compose.png) |

| Pictures with | Terminals |
|---|---|
| kitty graphics | kitty, Ghostty |
| sixel | foot, mlterm, Windows Terminal 1.22+ |
| iTerm2 images | iTerm2, WezTerm |

Other terminals get text. On kitty, the selected post's video plays in the timeline without sound; the settings turn that off, as does `BSKY_INLINE_VIDEO=0`, `MSKY_INLINE_VIDEO=0`, `MSTDN_INLINE_VIDEO=0` or `NSTR_INLINE_VIDEO=0`.

CLI usage errors point to the failing subcommand’s help and retain suggestions for mistyped subcommands. In mstdn, `--host` or `MSTDN_HOST` also prefills the editable login server field opened with `A` then `a`.

All four have the same 42 themes, columns, notifications and direct messages, show a count of new posts that `R` loads, and remove location data from the photos and videos they post. msky's chat needs a server that offers Misskey's chat API (misskey.io does not). bsky speaks nine languages; msky, mstdn and nstr speak English and 日本語.

## Keys

On lists, these keys are shared by all four: `+` `x` add and remove a column, `j` `k` move, `R` or `F5` load new posts, `v` `space` open the thread or the pictures and video, `/` searches, `A` `T` `s` open accounts, themes and settings, and `?` `q` help and quit. The mouse wheel scrolls, and a click selects, opens, or switches tab or column.

`s`, `A`, `T` and `?` open settings, accounts, themes and key help from the timeline, search results, columns, notifications, profiles, conversation lists and threads. These navigation keys also work as a visitor, including on tabs that show a login hint. No Profile tab visit is needed for settings. A menu or text field takes the keys while it is open: typing `s`, `?`, `A`, `T` or `q` in the search box or composer inserts that character.

`q` quits from content screens, including a thread. In settings, accounts, themes, help and the media viewer, `q` or `Esc` closes the open menu or viewer without quitting. `?` also closes help. `Esc` cancels a search edit or draft, returns from a thread or search results, and leaves the top-level timeline running. A theme preview is discarded when its picker is cancelled. Posting and other write actions require login; login forms and other dialogs use the keys shown in their own hints.

These keys differ:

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

Bluesky, Mastodon and Nostr translate the footer help hint, picture capability description and Shift-selection guidance into the selected screen language.
