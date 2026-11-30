# Changelog

Each release includes all four clients and terminal-kit at the same version. A client without new entries is listed as No changes.

## [Unreleased]

## [0.17.1] - 2026-11-30

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.17.1 |
| msky | misskey-terminal-client | 0.17.1 |
| mstdn | mastodon-terminal-client | 0.17.1 |
| nstr | nostr-terminal-client | 0.17.1 |
| Shared library | terminal-kit | 0.17.1 |

### bsky

- A link to a web page that redirects to an address on your own network no longer gets a link card, so that page's title, description and picture are not published with the post.
- On a profile, a failed reload with R no longer stops further posts from loading.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.1/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

No changes.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.1/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- The full-screen client no longer crashes when a thread loaded ahead of time or a direct message holds a post that a filter hides.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.1/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

No changes.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.1/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

No changes.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.1/crates/terminal-kit/CHANGELOG.md) for details.

## [0.17.0] - 2026-11-30

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.17.0 |
| msky | misskey-terminal-client | 0.17.0 |
| mstdn | mastodon-terminal-client | 0.17.0 |
| nstr | nostr-terminal-client | 0.17.0 |
| Shared library | terminal-kit | 0.17.0 |

### bsky

- Read authors, profiles, threads and posts without logging in, and open a visitor view with Esc on the first login form.
- Save original image and video blobs from the author's PDS, falling back to the CDN or HLS with a notice that says why. Add `download --info`, `--max-size` and multiple posts.
- Add `thread -n`, search sort, date, language, author and hashtag options, `--cursor` and `--exclude-author`.
- The full-screen tabs are now `1` Timeline, `2` Notifications, `3` Profile and `4` Chat, so the numeric keys for Chat, Notifications and Profile change. `s` opens settings from content screens.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.0/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- Add `thread -n`, `download --info`, `--cursor` and hashtag search through Misskey's hashtag endpoint.
- Choose download extensions from the file's bytes, so WebP declared as JPEG is saved as `.webp`, and name files by author.
- Open Local after leaving the first login screen as a visitor, and fetch the server list only when asked.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.0/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- Add `thread -n`, `download --info`, `--cursor` and `--exclude-author`, and name downloads by account and status.
- Choose download extensions from the file's bytes instead of the URL.
- Prefill the full-screen login server with `--host` or `MSTDN_HOST`, and count a content warning in the composer as Mastodon does.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- `nstr login` asks for what its options leave out, offers search relays, and the first start opens a login form. A pasted secret key is refused.
- Read search, authors, notes, threads and downloads without an account, using default relays or `--relay`.
- Add `--cursor`, `--exclude-author` and `download --info`, show the author's name in `note`, and explain when no relay supports text search.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- Share download format detection and saving, usage errors, startup graphics detection that keeps typed keys, and a key contract test for the four clients.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.17.0/crates/terminal-kit/CHANGELOG.md) for details.

## [0.16.0] - 2026-11-29

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.16.0 |
| msky | misskey-terminal-client | 0.16.0 |
| mstdn | mastodon-terminal-client | 0.16.0 |
| nstr | nostr-terminal-client | 0.16.0 |
| Shared library | terminal-kit | 0.16.0 |

### bsky

- Add mouse navigation, periodic timeline updates, inline video playback and shared footer and viewer controls.
- Refresh the layout, contrast, avatars and search while preserving the selected timeline position.
- Standardize JSON output across clients, retain server objects with `--raw`, and add `whoami` and post previews.
- Improve concurrent uploads, pagination, chat refreshes, input handling and shutdown after writes.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.16.0/crates/bluesky-terminal-client/CHANGELOG.md) for details and JSON migration keys.

### msky

- Add mouse navigation, streaming timeline updates, inline video playback and shared footer and viewer controls.
- Support several accounts on one server and specified recipients in commands and the composer.
- Refresh the layout, contrast, avatars and search, and standardize JSON output across clients.
- Fix input handling, error messages, text wrapping and shutdown after writes.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.16.0/crates/misskey-terminal-client/CHANGELOG.md) for details and JSON migration keys.

### mstdn

- Add mouse navigation, streaming timeline updates with polling fallback, and inline video playback.
- Support several accounts on one server and respect Mastodon hide, warn and blur filters.
- Refresh the layout, contrast, avatars and shared footer and viewer controls.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.16.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- Add mouse navigation, persistent relay subscriptions with reconnection, and inline video playback.
- Refresh the layout, contrast, avatars and shared footer and viewer controls.
- Improve plain text posts and notifications, local post previews, picture placement and composer backgrounds.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.16.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- Share footer hints, media viewer chrome, inline video scheduling and mouse input across the clients.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.16.0/crates/terminal-kit/CHANGELOG.md) for details.
