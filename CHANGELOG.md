# Changelog

Each release includes all four clients and terminal-kit at the same version. A client without new entries is listed as No changes.

## [Unreleased]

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
