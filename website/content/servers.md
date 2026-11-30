---
title: Servers
description: The servers and relays bsky, msky, mstdn and nstr are tested against.
---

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

The PDS has no AppView, so bsky's tests there cover login, posts, deletion, image uploads and the records of replies, likes, reposts and profiles, but not timelines or search. The [compatibility record](https://github.com/nao1215/social-terminal-clients/blob/main/doc/compat.md) lists what passed on each server. All four clients also run against mock servers in every pull request; those check screens, requests and files, not how a real server answers.
