---
title: Environment
description: The environment variables bsky, msky, mstdn and nstr read.
---

| Meaning | bsky | msky | mstdn | nstr |
|---|---|---|---|---|
| Account or server for this run | `BSKY_ACCOUNT` (also `-a`) | `MSKY_HOST` (also `--host`) | `MSTDN_HOST` (also `--host`) | `-a` only |
| Login in place of the saved one, for CI | `BSKY_IDENTIFIER` and `BSKY_APP_PASSWORD` | `MSKY_TOKEN`, with `MSKY_HOST` | `MSTDN_TOKEN`, with `MSTDN_HOST` | `NSTR_PUBLIC_KEY` and `NSTR_RELAYS`, with `NSTR_BUNKER` to post |
| Config folder | `BSKY_CONFIG_DIR` | `MSKY_CONFIG_DIR` | `MSTDN_CONFIG_DIR` | `NSTR_CONFIG_DIR` |
| Picture cache; `off` for none | `BSKY_CACHE_DIR` | `MSKY_CACHE_DIR` | `MSTDN_CACHE_DIR` | No cache |
| Where files are saved | `BSKY_DOWNLOAD_DIR` | `MSKY_DOWNLOAD_DIR` | `MSTDN_DOWNLOAD_DIR` | Platform `Downloads/nstr` folder |
| `kitty`, `sixel` or `iterm2` | `BSKY_GRAPHICS` | `MSKY_GRAPHICS` | `MSTDN_GRAPHICS` | `NSTR_GRAPHICS` |
| Timeline video; `0` off, `1` on | `BSKY_INLINE_VIDEO` | `MSKY_INLINE_VIDEO` | `MSTDN_INLINE_VIDEO` | `NSTR_INLINE_VIDEO` |
| Program that opens links | `BSKY_BROWSER` | `MSKY_BROWSER` | `MSTDN_BROWSER` | System default |

bsky also reads `BSKY_PUBLIC_API` (visitor AppView), `BSKY_SERVICE` (the PDS to log in to, also `--service`), `BSKY_VIDEO_SERVICE` and `BSKY_LINK_CARDS=off`. `LANG` picks the language unless the settings choose one (mstdn and nstr read `LC_ALL` and `LC_MESSAGES` first), and `NO_COLOR` turns color off.

With these variables set, the commands write nothing to the config folder. bsky logs in with the app password at the start of each command and keeps the tokens in memory; its full-screen client still uses the saved logins. nstr reads no secret key from the environment and posts through the NIP-46 signer that `NSTR_BUNKER` names. When bsky or nstr finds only part of its login set (one of `BSKY_IDENTIFIER` and `BSKY_APP_PASSWORD`, or `NSTR_BUNKER` without `NSTR_PUBLIC_KEY` and `NSTR_RELAYS`), it uses the saved login and prints a warning on stderr naming the missing variables, never their values.
