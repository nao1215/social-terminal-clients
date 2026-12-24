# Changelog

Each release includes all four clients and terminal-kit at the same version. A client without new entries is listed as No changes.

## [Unreleased]

## [0.21.1] - 2026-12-24

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.21.1 |
| msky | misskey-terminal-client | 0.21.1 |
| mstdn | mastodon-terminal-client | 0.21.1 |
| nstr | nostr-terminal-client | 0.21.1 |
| Shared library | terminal-kit | 0.21.1 |

This release updates serde_json from 1.0.154 to 1.0.157 in the distributed clients and the fuzz workspaces. It includes fixes for [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html).

### bsky

- Updated the fuzz workspace to use the same patched serde_json release as the client.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.1/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- Test failures no longer print entire errors or pending jobs. The fuzz workspace now uses the patched serde_json release.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.1/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- Numbered lists in a post no longer wrap back to zero after the largest 64-bit unsigned integer.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.1/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- NIP-44 now uses RustCrypto HKDF for key derivation. NIP-46 obtains each request ID and nonce directly from the system random number generator. The message format is unchanged.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.1/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- Terminals that report graphics support without a usable cell size fall back to text to avoid displaying images at the wrong scale. An explicitly selected protocol still takes precedence.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.1/crates/terminal-kit/CHANGELOG.md) for details.

## [0.21.0] - 2026-12-02

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.21.0 |
| msky | misskey-terminal-client | 0.21.0 |
| mstdn | mastodon-terminal-client | 0.21.0 |
| nstr | nostr-terminal-client | 0.21.0 |
| Shared library | terminal-kit | 0.21.0 |

### bsky

- The full-screen client frames its main view in a rounded border titled with the view's name, and announces posts waiting to be shown in a `3 new` pill on the frame's top edge; a click or `R` loads them. Below 50 columns or 12 rows the old layout returns.
- The selected post gets a background tint from the theme, and the author row steps the name, handle and time down in color.
- The frame and the status bar no longer show the list position (`Timeline 1/11`), whose count only grew as pages loaded; the picture viewer keeps `1/4`.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.0/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- The full-screen client frames its main view in a rounded border titled with the view's name, and announces posts waiting to be shown in a `3 new` pill on the frame's top edge; a click or `R` loads them. Below 50 columns or 12 rows the old layout returns.
- The selected post gets a background tint from the theme, and the author row steps the name, handle and time down in color.
- The frame and the status bar no longer show the list position (`Timeline 1/11`), whose count only grew as pages loaded; the picture viewer keeps `1/4`.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.0/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- The full-screen client frames its main view in a rounded border titled with the view's name, and announces posts waiting to be shown in a `3 new` pill on the frame's top edge; a click or `R` loads them. Below 50 columns or 12 rows the old layout returns.
- The selected post gets a background tint from the theme, and the author row steps the name, handle and time down in color.
- The frame and the status bar no longer show the list position (`Timeline 1/11`), whose count only grew as pages loaded; the picture viewer keeps `1/4`.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- The full-screen client frames its main view in a rounded border titled with the view's name, and announces posts waiting to be shown in a `3 new` pill on the frame's top edge; a click or `R` loads them. Below 50 columns or 12 rows the old layout returns.
- The selected post gets a background tint from the theme, and the author row steps the name, handle and time down in color.
- The frame and the status bar no longer show the list position (`Timeline 1/11`), whose count only grew as pages loaded; the picture viewer keeps `1/4`.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- `chrome::panel` frames the main view and shows the waiting arrivals on its top edge; on a framed screen `chrome::new_posts` and the view name in `chrome::status` give way to it.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.21.0/crates/terminal-kit/CHANGELOG.md) for details.

## [0.20.1] - 2026-12-02

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.20.1 |
| msky | misskey-terminal-client | 0.20.1 |
| mstdn | mastodon-terminal-client | 0.20.1 |
| nstr | nostr-terminal-client | 0.20.1 |
| Shared library | terminal-kit | 0.20.1 |

### bsky

- With only one of `BSKY_IDENTIFIER` and `BSKY_APP_PASSWORD` set, commands use the saved login again, as in 0.18.0, and print a one-line warning naming the missing variable; 0.20.0 stopped them with a usage error.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.1/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

No changes.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.1/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

No changes.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.1/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- Unless both `NSTR_PUBLIC_KEY` and `NSTR_RELAYS` are set, commands and the full-screen client use the saved account again, as in 0.18.0, and print a one-line warning naming the missing variables; 0.20.0 stopped them with exit 1.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.1/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- `cli::partial_env_warning` words that warning for bsky and nstr.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.1/crates/terminal-kit/CHANGELOG.md) for details.

## [0.20.0] - 2026-12-02

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.20.0 |
| msky | misskey-terminal-client | 0.20.0 |
| mstdn | mastodon-terminal-client | 0.20.0 |
| nstr | nostr-terminal-client | 0.20.0 |
| Shared library | terminal-kit | 0.20.0 |

v0.19.0 was never tagged or published, so this release also carries its changes, listed in the 0.19.0 section of each changelog: `search --accounts` in msky and nstr, `--cursor` for mstdn text and account searches, and more help and messages in Japanese.

### bsky

- `BSKY_IDENTIFIER` and `BSKY_APP_PASSWORD` log each command in with an app password, without a saved login and without writing to the config folder.
- With `--json`, posts have `links`, the web addresses their text links to; `post` and `post --dry-run --json` print them too, and the dry run prints `action`.
- A picture whose download failed is fetched again after 2 seconds, backing off to 30 seconds.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.0/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- With `--json`, posts have `links`; `post --dry-run --json` prints `action`, `characters` and `maxCharacters` as the other clients do.
- A picture whose download failed is fetched again after 2 seconds, backing off to 30 seconds.
- A JPEG that claims more pixels than 512 MiB holds is refused before upload instead of stopping msky.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.0/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- With `--json`, posts have `links`; `post --dry-run --json` prints `action` as the other clients do.
- A picture whose download failed is fetched again after 2 seconds, backing off to 30 seconds.
- A JPEG that claims more pixels than 512 MiB holds is refused before upload instead of stopping mstdn.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- `NSTR_PUBLIC_KEY`, `NSTR_RELAYS` and `NSTR_BUNKER` describe the account without a config file; posting goes through the NIP-46 signer, and no secret key is read from the environment.
- `nstr author --filter` takes `with-replies`, `no-replies`, `media`, `video` and `threads`.
- With `--json`, posts have `links`; `post --dry-run --json` also prints the keys the other clients print.
- A picture whose download failed is fetched again after 2 seconds, backing off to 30 seconds.
- A JPEG that claims more pixels than 512 MiB holds is refused before upload instead of stopping nstr.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- `Images` retries a failed picture after 2 seconds, doubling up to 30 seconds, and `media::metadata::strip` refuses JPEGs that claim too many pixels to turn upright.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.20.0/crates/terminal-kit/CHANGELOG.md) for details.

## [0.19.0] - 2026-12-01

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.19.0 |
| msky | misskey-terminal-client | 0.19.0 |
| mstdn | mastodon-terminal-client | 0.19.0 |
| nstr | nostr-terminal-client | 0.19.0 |
| Shared library | terminal-kit | 0.19.0 |

### bsky

No changes.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.19.0/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- `msky search QUERY --accounts` finds accounts by name, with `--json` and `--cursor` to go on. Without a login, a server that refuses the search (misskey.io does) gets a hint to log in.
- In a Japanese locale, help lines and messages that have a translation are shown in Japanese; before, `msky` commands showed them in English.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.19.0/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- `mstdn search` continues text and account searches with `--cursor` and prints `next: --cursor N` after a full page, as hashtag searches already did.
- The search help says that the server decides what matches, and the download help says that identical files are reused.
- Search errors are shown in Japanese in a Japanese locale.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.19.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- `nstr search TEXT --accounts` finds accounts by name on the NIP-50 search relays, `wss://search.nos.today` without an account. `profile --json` also carries `nip05`.
- Search hints and errors are shown in Japanese in a Japanese locale.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.19.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- `paging` reads searches that page by offset, shared by mstdn and msky.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.19.0/crates/terminal-kit/CHANGELOG.md) for details.

## [0.18.0] - 2026-12-01

| Client | Crate | Version |
|---|---|---|
| bsky | bluesky-terminal-client | 0.18.0 |
| msky | misskey-terminal-client | 0.18.0 |
| mstdn | mastodon-terminal-client | 0.18.0 |
| nstr | nostr-terminal-client | 0.18.0 |
| Shared library | terminal-kit | 0.18.0 |

### bsky

- `bsky download` also saves the picture or video a post links to, and the picture of its link card; other links are listed with `--json` and in the `--info` file. A link to your own network is never asked for.
- On kitty, a video sends about a fifth of the data in a large terminal and keeps 15 pictures a second.
- A video opened with Space in the viewer starts from what was read ahead: 0.33 s to the first picture instead of 1.44 s in a measurement.
- Holding j through a list no longer stops at the end of each page while the next one loads.
- Without logging in, pages, searches and profiles reuse their connections instead of opening a new one each time.
- A command whose refreshed login cannot be saved goes on with a warning instead of failing.

See the [bsky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.18.0/crates/bluesky-terminal-client/CHANGELOG.md) for details.

### msky

- `msky download` also saves the picture or video a note links to; other links are listed with `--json` and in the `--info` file.
- On kitty, a video sends about a fifth of the data in a large terminal.
- A server that answers a burst with `Retry-After: 0` is waited for 1, 2 and 4 seconds instead of asked again at once.

See the [msky changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.18.0/crates/misskey-terminal-client/CHANGELOG.md) for details.

### mstdn

- `mstdn download` also saves the picture or video a post links to, and the picture of its preview card; other links are listed with `--json` and in the `--info` file.
- On kitty, a video sends about a fifth of the data in a large terminal.
- A server that answers a burst with `Retry-After: 0` is waited for 1, 2 and 4 seconds instead of asked again at once.

See the [mstdn changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.18.0/crates/mastodon-terminal-client/CHANGELOG.md) for details.

### nstr

- `nstr search TEXT` works without an account: text search goes to `wss://search.nos.today`.
- `nstr download` also saves the picture or video a note links to; other links are listed with `--json` and in the `--info` file.
- On kitty, a video sends about a fifth of the data in a large terminal.

See the [nstr changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.18.0/crates/nostr-terminal-client/CHANGELOG.md) for details.

### terminal-kit

- The video player sends a kitty picture at the video's own size and lets kitty scale it to its box.

See the [terminal-kit changelog](https://github.com/nao1215/social-terminal-clients/blob/v0.18.0/crates/terminal-kit/CHANGELOG.md) for details.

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
