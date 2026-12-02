---
title: Log in
description: How bsky, msky, mstdn and nstr log in, keep several accounts, and what each reads without an account.
---

Run a client without a command to open the full-screen client.

| Client | Logs in with | Without a login |
|---|---|---|
| bsky | `bsky login`, the first start, or `A` then `a` in the client: your handle and an [app password](https://bsky.app/settings/app-passwords) | Public authors, profiles, notes, threads, downloads and account search; Esc on the first login form opens the visitor view |
| msky | `msky login`, the first start, or `A` then `a` in the client: MiAuth in the browser | `esc` opens Local, falling back to Global when Local is disabled |
| mstdn | `mstdn login`, or `A` then `a` in the client: the server name, then OAuth in the browser | `mstdn` reads the local and federated timelines |
| nstr | `nstr login`, the first start, or `A` then `a` in the client: an account name, your key file (or a NIP-46 bunker URI and your public key, or only your npub to read) and relays | Search, author, note, thread and download; use `--relay URL` to choose relays |

bsky uses `https://public.api.bsky.app` without a saved account (`BSKY_PUBLIC_API` overrides it). `author`, `profile HANDLE`, `note`, `thread`, `download` and `search --accounts` support visitors. Public post search is unavailable: log in or read an author or thread instead. In the visitor view, `/` searches accounts, Enter opens a profile, `v` opens a thread, and `A` then `a` opens login. Private tabs explain how to log in. `post` still writes a post and requires an account.

nstr can search, read an author, note or thread, and download attachments without an account. These commands default to `wss://relay.damus.io` and `wss://nos.lol`, and text search to `wss://search.nos.today`, since neither of the two offers it; when an account exists they use its relays. Repeat `--relay URL` to override either list for one command (1 to 16 URLs, `wss://` or `ws://` on localhost). Text search requires the relay to advertise NIP-50, and when none completes the search and at least one lacks NIP-50 the error's hint says to pass one with `--relay`; saved accounts keep their separate `searchRelays` unless `--relay` is supplied. Author identifiers accept npub, hex or nprofile. The timeline, notifications and account actions still require login. nstr checks the ID and signature of every event it reads.

For an account, choose one to sixteen relays. If you already use Nostr, export the secret key (nsec) from your app; if not, create an account in a Nostr app first. Save the nsec as one line in a file. Login makes the file private on Unix; ctrl+o in the login form browses for it. Both the CLI prompt and the form offer optional search relays, saved as `searchRelays` in the account configuration. Leave them empty to use the reading relays for search, as anonymous reading does. In the form, Enter on Relays saves with this default; Tab moves to Search relays when you want a different list, and Ctrl+S saves. Text search still needs a relay that advertises NIP-50. For an existing account without search relays, set `searchRelays` in its configuration or run `nstr search TEXT --relay URL` with a NIP-50 relay.

When `--host` or `MSKY_HOST` is supplied, msky's login screen preselects that server and fetches the public server list only when requested with `s`.

## Without a saved login

A job with no one at the keyboard, such as a CI job, can log in from the environment and save nothing. The [environment](../environment/) page lists the variables.

```yaml
- name: Post
  env:
    BSKY_IDENTIFIER: alice.example
    BSKY_APP_PASSWORD: ${{ secrets.BSKY_APP_PASSWORD }}
  run: bsky post "hello"
```

bsky logs in with the app password for each command. msky and mstdn take an access token made in the server's settings (`MSKY_TOKEN`, `MSTDN_TOKEN`). nstr takes the account's public key and relays, and a NIP-46 bunker URI to post (`NSTR_PUBLIC_KEY`, `NSTR_RELAYS`, `NSTR_BUNKER`); it never takes a secret key. With only part of the login set, bsky and nstr use the saved login and print a warning naming what is missing.

## Accounts

`bsky accounts`, `msky accounts`, `mstdn accounts` and `nstr accounts` list saved accounts. All four keep several accounts. `-a` picks one for a run (`-a alice.example` for bsky, `-a @alice@host` for msky and mstdn, `-a NAME` for nstr), and `A` switches in the full-screen client.
