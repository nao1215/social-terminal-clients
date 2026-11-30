---
description: bsky, msky, mstdn and nstr are unofficial Bluesky, Misskey, Mastodon and Nostr clients for the terminal. Each opens a full-screen client that draws pictures and videos, and has commands for scripts.
---

`bsky`, `msky`, `mstdn` and `nstr` are unofficial clients for [Bluesky](https://bsky.app), [Misskey](https://misskey-hub.net), [Mastodon](https://joinmastodon.org) and [Nostr](https://nostr.com). Each opens a full-screen client that draws pictures and videos in the terminal, and has commands for scripts.

| bsky (Bluesky) | msky (Misskey) |
|---|---|
| ![bsky: the timeline scrolled, a picture full screen, then a thread](/img/bsky/demo.gif) | ![msky: the timeline scrolled, a picture full screen, then a thread](/img/msky/demo.gif) |

| mstdn (Mastodon) | nstr (Nostr) |
|---|---|
| ![mstdn: the timeline scrolled, a picture full screen, then a thread](/img/mstdn/demo.gif) | ![nstr: the timeline scrolled, a picture full screen, then a thread](/img/nstr/demo.gif) |

## First run

```sh
brew install nao1215/tap/bsky
```

```sh
bsky
```

The first start asks for your handle and an [app password](https://bsky.app/settings/app-passwords). `msky`, `mstdn` and `nstr` open the same way; [Log in](/login/) says what each one asks for.

## Where to go

- [Install](/install/): Homebrew, Cargo, release archives, and how to verify a release
- [Log in](/login/): what each client asks for, and what works without an account
- [Commands](/commands/): the commands for scripts, `--json`, paging and exit codes
- [Downloads](/downloads/): how pictures and videos are saved and named
- [Full screen](/full-screen/): the keys, the terminals that draw pictures, and themes
- [Environment](/environment/): the environment variables of each client
- [Servers](/servers/): the servers and relays the clients are tested against
- [Compared](/comparison/): other terminal clients for the same networks
- [Testing](/testing/): how the clients are tested
