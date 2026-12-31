# Changelog

All notable changes to nstr (the nostr-terminal-client crate) are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Fixed

- Keys typed in a box while a task was running, such as the Chat tab reading the conversation again every 15 seconds, were dropped, so a private message could lose its first letters. Typing now goes on, and only sending waits for the task to end.

## [0.21.1] - 2026-12-24

### Changed

- NIP-44 now uses RustCrypto HKDF for key derivation. NIP-46 obtains each request ID and nonce directly from the system random number generator. The message format is unchanged.

- The NIP-44 and NIP-46 tests and fuzz targets now vary their keys and nonces. The fuzz workspace uses serde_json 1.0.157.

## [0.21.0] - 2026-12-02

### Changed

- The full-screen client draws its main view (the timeline, a thread, the notifications, a profile, the chat, search results and the columns) in a rounded frame whose top edge names the view. Posts that arrived and are not shown yet are announced in a pill at the right end of that edge (`3 new`), which a click or `R` loads. On a terminal narrower than 50 columns or shorter than 12 rows the frame gives way to the rule under the header, the status bar names the view and the header announces the arrivals, as before.
- The selected post keeps its bar and gets a background tint taken from the theme's accent; the terminal and monochrome themes, whose background is not known, keep only the bar.
- The status bar and the frame no longer show the selected position (`Timeline 1/11`): its count was only the posts loaded so far and grew with every page. Under the frame the status bar starts with the keys. The picture viewer still shows `1/4`.
- In a post's author row the display name, the handle and the time step down in color, and the client's badge in the header is no longer drawn like the tab being shown.

## [0.20.1] - 2026-12-02

### Fixed

- With only some of `NSTR_PUBLIC_KEY`, `NSTR_RELAYS` and `NSTR_BUNKER` set, such as a variable another program reads, commands and the full-screen client stopped with exit 1. Unless `NSTR_PUBLIC_KEY` and `NSTR_RELAYS` are both set, nstr now uses the saved account, as in 0.18.0, and prints a one-line warning on stderr naming the missing variables. The bunker URI is not shown.

## [0.20.0] - 2026-12-02

### Added

- `NSTR_PUBLIC_KEY`, `NSTR_RELAYS` and `NSTR_BUNKER` describe the account in place of a saved one, as `publicKey`, `relays` and `bunker` do in `config.json`, so a job with no one at the keyboard needs no config file. There is still no way to give a secret key: posting goes through the NIP-46 signer.
- `nstr author --filter` takes `with-replies` (the default), `no-replies`, `media`, `video` and `threads`, as `author` of bsky, msky and mstdn does. Pages are read until there are `--limit` notes.
- With `--json`, a post has `links`: the web addresses its text links to, in order and each once. `post` prints the `links` of the post it made, and `post --dry-run --json` those of the post it would make. The addresses of the note's files are left out.
- `post --dry-run --json` also prints the keys bsky, msky and mstdn print: `host` (null), `username` (the npub), `post` with `text`, `cw`, `visibility`, `replyId`, `quoteId`, `files` and `links`, `characters` and `maxCharacters` (null). The earlier keys stay.

### Fixed

- A picture whose download failed is fetched again 2 seconds later, then 4, 8 and 16, and every 30 seconds after that; before, it showed × for 30 seconds after any failure.
- Uploading a JPEG that EXIF says to turn, whose header claims more pixels than 512 MiB holds, is refused instead of stopping nstr on a failed memory allocation.

## [0.19.0] - 2026-12-01

### Added

- `nstr search TEXT --accounts` finds accounts by name: it searches profiles (kind 0) on the NIP-50 search relays, `wss://search.nos.today` without an account, and prints each npub, name, NIP-05 address and the first line of the about text, newest profile first and one per key. With `--json` it prints account objects with `id` (the public key) and `npub`. A `#tag` with `--accounts` is a usage error, and `--cursor` does not apply. `profile --json` also carries `nip05`.

### Fixed

- The hints for a text search without a NIP-50 relay and the error for an empty search query are shown in Japanese in a Japanese locale.

## [0.18.0] - 2026-12-01

### Added

- `nstr download` saves a picture or a video that a note links to without a media extension as `<author>-<note id>-link<n>.<ext>`. Other links are listed with `--json` and in the `--info` file. A link to your own network, directly or through a redirect, is never asked for.

### Changed

- On kitty, a video plays with a fraction of the data it took: each picture is sent at the size of the video (no larger than its box), and kitty scales it to the box. In a 200 x 60 terminal a 640 x 360 video went from about 50 to 100 MB a second to 19 MB a second, and it kept 15 pictures a second on a busy computer where it had dropped to 0 to 4.
- `nstr search TEXT` works without an account: text search goes to `wss://search.nos.today`, a relay that offers it (NIP-50), since neither default relay does. The hint when no relay can search now names it.

## [0.17.1] - 2026-11-30

No changes.

## [0.17.0] - 2026-11-30

Offer optional search relays in CLI and full-screen login, using the reading relays when left empty. Save both paths through the shared login details and include a concrete search command in the missing-configuration error. Translate the new prompts and error into Japanese.

Resolve author metadata for `note` through the path used by `thread`, so text and JSON include the available display name. Retry failed NIP-11 information fetches after five seconds instead of caching missing capabilities for the rest of the process; keep successful capability responses cached.

Apply top-level `--relay` overrides to search, author, note, thread and download, combining them with overrides after the subcommand. Reject them on unsupported commands. Clarify that `thread -n/--limit` counts replies, excluding ancestors and the requested note.

Close settings, accounts and themes with `q` without quitting, discarding a cancelled theme preview. Check shared full-screen navigation and text input against the terminal-kit contract and exercise menu cancellation with the local E2E relay.

Use the shared byte-first download format detector and retain HTTP Content-Type as a fallback before declared attachment MIME.

Point CLI usage errors to the failing subcommand’s help and preserve clap’s suggestions for mistyped subcommands, keeping the exit status and JSON error fields unchanged.

Show the NIP-50 search hint when no relay completes a text search and at least one refuses it for lacking NIP-50, even alongside network failures; keep the existing exit status. A failed full-screen search preserves the previous title and counter as well as its content.

Advance to the public-key field on Enter with an empty key-file field; Ctrl+O still chooses a file. Esc on the first login form opens a visitor view when no account exists, with public search, result threads, authors and downloads. Account tabs and write actions explain how to log in with A then a. Add repeatable `nstr --relay URL` for full-screen reading. Visitor columns are kept only for the session.

Explain how to save attachments or open the post when the terminal cannot display pictures or video. Save CLI and full-screen downloads in the platform Downloads/nstr folder, retaining `download -o DIR`; full-screen confirmations name the files and folder. Add Japanese translations for the new screen text.

Preserve keys typed during startup graphics detection on Unix, and stop waiting after the terminal status reply or a fixed two-second deadline.


Allow search, author, note, thread and download without an account. Use wss://relay.damus.io and wss://nos.lol by default, or repeat --relay to override saved or default relays for that command. Require secure WebSocket URLs except on localhost.

When no relay accepts a text search, `nstr search` adds a hint to the error: pass a NIP-50 relay with `--relay URL` or search a #hashtag, and with a saved account, alternatively set `searchRelays`. The full-screen search shows a short translated version of that hint, naming `searchRelays` and #hashtags.

Translate the help hint, picture capability description and mouse text-selection guidance in the full-screen client using the selected language.

Add --cursor and stderr continuation hints to search, author and timeline, retaining --before and its exclusive RFC 3339 timestamps. Cursor tokens use until timestamps and retain event IDs at shared timestamp boundaries to avoid omissions or duplicates. Add repeatable --exclude-author for search and timeline, accepting npub and hex keys while counting only printed posts.

Login explains keys, remote signers and relays in English and Japanese, makes owned regular key files private on Unix, and offers ctrl+o to browse for a key file with hidden folders visible. Validation errors and permission notices follow the selected language.

### Added

- `nstr login` in a terminal asks for what its options leave out: an account name (main by default), the key file or a NIP-46 bunker URI, the bunker's public key, and 1 to 16 relays. The key file's public key is derived from it and shown as an npub, `~/` is expanded, and the saved account becomes the one in use. Without a terminal the options are still required.

### Changed

- Save attachments through the shared download helper, reusing identical files and numbering different content with `-2`. Name files with the first 12 characters of the npub, first 12 hex characters of the event ID, a number from 1 and a MIME/byte-derived extension. Add `download --info` metadata sidecars, print paths in text mode and report `existing` in JSON; full-screen downloads use the same naming.
- An empty key file in `nstr login` or the form logs in to read only with the npub you type. The name prompt and form offer an unused name (`main`, then `main-2`) and refuse a saved one before the other questions. The introduction says how to get the nsec from the Nostr app you use and where to copy relays from, and a bunker asks for your account's npub rather than the bunker's key.

- The first start and `a` in Accounts open a login form with the same fields in place of the JSON editor. A pasted secret key is refused, and the account's npub is shown in the header when the profile has no name.

- Login checks the key file as posting does (a regular file, mode 600 on Unix, one nsec or hex key matching the public key), so a wrong file is reported then rather than at the first post. `nstr login --help` explains each option.

### Fixed

- `nstr login` without a terminal makes the first saved account the one in use, as it does in a terminal. `nstr accounts` marks the account in use with `*`, and `--json` gives each account `current`.
- A command run with no saved account says to run `nstr login`, and one run with saved accounts but none in use says to choose one with `nstr accounts --use NAME`, in place of only naming the missing config.json.
- Quitting waits for writes started before an account switch, and panicking jobs return an error and release their write counter.
- Settings and the read state are written through a synced, private temporary file named per process, as the other clients write theirs. Two running copies no longer share one `settings.json.tmp`, and a failed write no longer leaves the temporary file behind.

## [0.16.0] - 2026-11-29

Add mouse support for lists, tabs, columns, new post indicators and the picture viewer. A click selects an item and clicking the selected item performs its Enter action. Mouse capture is on by default and can be turned off in settings. Hold Shift to select terminal text in most terminals while capture is on.

Keeps relay subscriptions open after the first page and reconnects with backoff. New posts appear as a count in the header and stay out of the list until R loads them and selects the newest. The buffer holds 200 entries and refetches the first page after overflow. Check for new posts can be turned off in settings.

Use shared footer hints and media viewer chrome from terminal-kit. Search results show the back key and post actions. Keep the timeline visible behind the composer and attachment browser.

### Added

- Silent playback of the selected MP4/H.264 timeline video on kitty, with thumbnail restoration, a saved Inline video setting, and the `NSTR_INLINE_VIDEO` environment override. Startup reads are bounded and cancelled when the selection changes.

### Changed

- Secondary text (authors' handles, times, hints) is drawn at least 4.5:1 against the background in every theme. Palettes whose own dim color is fainter, such as Dracula and Catppuccin Latte, have it moved toward the text color until it reaches that contrast.
- Posts cut off at the bottom of the timeline keep their avatar visible when it fits and fit pictures into the remaining space when at least two rows are available. Authors without an avatar show their initial in a block colored by their handle, or in reverse video with a monochrome theme.

- The full-screen client has a new look shared by bsky, msky, mstdn and nstr: a header bar with the client name, the tabs, a breadcrumb for an open thread or search, and the account; a rule between posts; the selected post marked by the accent bar alone; and a status bar with the view, the position and the key hints. On a narrow terminal whole hints are left out from the end, and `? help` always stays.
- The `?` help shows the picture protocol in use, which was at the right end of the status bar.

### Added

- Avatars from each author's profile (the kind-0 `picture`), fetched over HTTPS without following redirects.

### Fixed

- Plain-text posts and notifications now show display names, content warnings, attachment counts and blank separators, with repost attribution and no invented engagement counts.
- Post dry runs now print the draft, reply, quote, warning and attachment details, plus relay hosts and the public account identifier when local configuration is available, without networking, signing or uploading.
- Pictures and video previews are drawn under the note's text, as in the other clients, instead of at the left edge of the screen.

## [0.1.0] - 2026-11-29

First release of nstr.

### Added

- NIP-01 event hashing, BIP-340 signing and verification, and NIP-19 npub, nsec, note, nprofile and nevent encoding and decoding.
- Synchronous WebSocket relay operations with concurrent configured relays, deadlines, verified events, deduplication, pagination, subscription closure and matching publication acknowledgements.
- `nstr whoami`, `timeline`, `notifications` and `post`, with positive `-n` limits, shared `--json` output, terminal-safe text and broken-pipe handling.
- Public-key reading and user-provided signing key files, checked for Unix permissions and agreement with the configured public key.
- Configuration from `<NSTR_CONFIG_DIR>/config.json` when the environment variable is non-empty, otherwise from `<platform config dir>/nstr/config.json`, following the other clients' config directory convention.
- Unit and property tests, published protocol vectors, and CLI integration tests using local fake relays and generated test keys.
- NIP-46 remote signing for `post` through a `bunker` URI, with ephemeral client keys, NIP-44 v2 encryption, signer identity and signed-note checks, and authorization URL instructions on stderr.
- Full-screen client when `nstr` runs without a command, with Home, Notifications, Profile and Chat tabs, automatic paging, threads, English and Japanese help, and saved theme and language choices.
- Full-screen posting and NIP-10 replies with Ctrl+S, kind-7 reactions and kind-6 reposts, using key files or NIP-46 bunkers with authorization URLs shown in the client.
- Immediate reaction and repost feedback with rollback when no relay accepts, relay response counts and warning messages, clipboard copying of nevent identifiers, and pictures from content URLs and imeta tags.
- Exit status 2 when the full-screen client cannot use an interactive terminal.
- Commands for individual notes, threads, author profiles, search, reactions, reposts, deletion requests, relationships, public reports and profile updates.
- Saved account configurations with per-command selection, account switching and local read state.
- Stdin posts, side-effect-free draft previews, replies, quotes, content warnings, Blossom attachments with metadata removed, downloads and media fields in JSON output.
- NIP-17 private messages using NIP-44 seals and gift wraps, published DM relay lists, and remote-signer encryption and decryption.
- Full-screen search, author profiles, chat, actions, account management, pinned columns, profile editing with avatar/banner uploads, attachment selection, video playback, downloads, custom emoji and content-warning folding.
- A bounded picture cache, author metadata in lists, unread notification counts and thread read-ahead.
- Exit status 5 for unavailable search configuration, media configuration, DM inboxes and missing events.
- Hashtag searches on normal relays and text searches restricted to configured relays advertising NIP-50, with shared pagination and relay limits.
- NIP-42 relay authentication through key files and NIP-46 bunkers for all publications, including private-message gift wraps.
- Follow notifications alongside mentions, replies, quotes, reactions and reposts.
- Partial read results remain available when the optional mute-list fetch times out.
- Thread read-ahead is invalidated after accepted writes so newly sent replies appear when reopening a thread.
- Home and Notifications fetch mute lists alongside timeline data, shortening startup on slow relays while applying mutes before displaying posts.
- `/` opens a search box above the list, results replace the timeline, and Esc restores the previous list and selection without refetching.
- NIP-11 discovery respects relay subscription, result and message size limits. Relay warnings and partial results survive missing EOSE messages; publication treats a duplicate acknowledgement as acceptance.
- A local relay demo reuses the E2E relay with distinct signed identities, small media derived from the author's files, a kitty recording script and a PTY verification spec. It displays npub identifiers, relay status, fictional zap discussions and NIP-05 profile text without payment or domain verification.
- Compatibility checks cover locally hosted strfry and nostr-rs-relay; fuzz targets and himorime benchmarks cover parsing, relay replies and first-post latency.
- Release packaging scripts and workflows produce archives, checksums, signatures, provenance, build attestations and third-party license texts for this crate.

### Fixed

- NIP-59 gift wraps draw fresh randomness rather than reusing a constant buffer.
- Video attachments are kept out of the picture decoder.
- Wide emoji keep adjacent counts aligned, and search footers follow the active search state.
