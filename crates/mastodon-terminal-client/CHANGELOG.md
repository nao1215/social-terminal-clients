# Changelog

All notable changes to mstdn (the mastodon-terminal-client crate) are documented here.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- A message stays on the status row for 5 seconds and an error for 10, as in bsky and msky, instead of 4 and 8.
- The questions that take a `y` (`D`, `M`, `B`, `x` on a column, `x` in the account list) show in the same box as in bsky and msky, the question over the keys that answer it.

### Fixed

- On a terminal smaller than 24x8 a question was not drawn but a `y` still answered it, so the post was deleted, the account muted or blocked, the column closed or the login removed with nothing on the screen. The key now leaves the question waiting until the screen can show it.
- A favourite, boost or deletion still on its way when the account changed was forgotten, so switching back before its answer came let the same key send it a second time. It now holds its post for the account that sent it until the answer comes, as in bsky, and another account may act on the post meanwhile. The spinner counts any write on its way after a switch, as it does reads only of the account in use.
- Logging out of the last account left the spinner waiting for a request that was never sent, and forgot the writes still on their way, so logging back in let the same key send one again.
- When the server was slow enough to answer a favourite, boost, deletion or follow only after the account had been switched to another and back, the answer was not shown. If the timeline was read again before the server took the write, the post looked untouched. It now shows whenever the account that sent it is in use, as in bsky.
- A post closed with Esc while it was still being sent, its pictures or video still uploading, was dropped without a word when `q` quit, because quitting waits 3 seconds at most. `q` now stays open and says the post is still being sent. Quitting again with `q` or `ctrl+c` quits as before.

## [0.21.1] - 2026-12-24

### Fixed

- A numbered list in a post that starts at the largest 64-bit number no longer goes back to 0 on its second item.

## [0.21.0] - 2026-12-02

### Changed

- The full-screen client draws its main view (the timeline, a thread, the notifications, a profile, the chat, search results and the columns) in a rounded frame whose top edge names the view. Posts that arrived and are not shown yet are announced in a pill at the right end of that edge (`3 new`), which a click or `R` loads. On a terminal narrower than 50 columns or shorter than 12 rows the frame gives way to the rule under the header, the status bar names the view and the header announces the arrivals, as before.
- The selected post keeps its bar and gets a background tint taken from the theme's accent; the terminal and monochrome themes, whose background is not known, keep only the bar.
- The status bar and the frame no longer show the selected position (`Timeline 1/11`): its count was only the posts loaded so far and grew with every page. Under the frame the status bar starts with the keys. The picture viewer still shows `1/4`.
- In a post's author row the display name, the handle and the time step down in color, and the client's badge in the header is no longer drawn like the tab being shown.

## [0.20.1] - 2026-12-02

No changes.

## [0.20.0] - 2026-12-02

### Added

- With `--json`, a post has `links`: the web addresses its text links to, in order and each once. `post` prints the `links` of the post it made, and `post --dry-run --json` those of the post it would make. mstdn reads a post's from its HTML, and the addresses of a draft as Mastodon counts them.
- `post --dry-run --json` prints `action: "post"`, as bsky, msky and nstr do.

### Fixed

- A picture whose download failed is fetched again 2 seconds later, then 4, 8 and 16, and every 30 seconds after that; before, it showed × for 30 seconds after any failure.
- Uploading a JPEG that EXIF says to turn, whose header claims more pixels than 512 MiB holds, is refused instead of stopping mstdn on a failed memory allocation.

## [0.19.0] - 2026-12-01

### Changed

- `mstdn search` continues text and account searches with `--cursor`, the number of results to skip, and prints `next: --cursor N` on stderr after a full page, as hashtag searches already did. The help says that the server decides what matches, and `mstdn download --help` says that identical files are reused and listed with `existing` in JSON.

### Fixed

- The search errors for a visitor's text search and for a `--cursor` that is not a number are shown in Japanese in a Japanese locale.

## [0.18.0] - 2026-12-01

### Added

- `mstdn download` saves a picture or a video that a post links to as `<author>-<post id>-link<n>.<ext>` and the preview card's picture as `<author>-<post id>-card.<ext>`. Other links are listed with `--json` and in the `--info` file, and a post with only links is no longer an error. A link to your own network, directly or through a redirect, is never asked for.

### Changed

- On kitty, a video plays with a fraction of the data it took: each picture is sent at the size of the video (no larger than its box), and kitty scales it to the box. In a 200 x 60 terminal a 640 x 360 video went from about 50 to 100 MB a second to 19 MB a second, and it kept 15 pictures a second on a busy computer where it had dropped to 0 to 4.

### Fixed

- When the server answers a burst of requests with `Retry-After: 0`, mstdn waits 1, 2 and 4 seconds between its three tries instead of trying again at once, so a rate limit that clears in a few seconds no longer ends the command.

## [0.17.1] - 2026-11-30

### Fixed

- The full-screen client no longer crashes when a thread loaded ahead of time or a direct message holds a post that a filter hides. Such posts are left out of threads and conversations, and the hidden-post placeholder is translated into Japanese.

## [0.17.0] - 2026-11-30

Add `thread -n/--limit` to bound replies while retaining ancestors and the requested status. Default to 20 replies and require at least one.

Check shared full-screen menu keys, return paths, quit and text input against the terminal-kit contract in logged-in and visitor views.

Choose download extensions from the response bytes before HTTP MIME through the shared detector. Use `.bin` when neither identifies an allowed format instead of trusting the URL extension.

Point CLI usage errors to the failing subcommand’s help and preserve clap’s suggestions for mistyped subcommands, keeping the exit status and JSON error fields unchanged. Prefill the full-screen login Server address with `--host` or `MSTDN_HOST`, allowing edits before Enter. Correct the Saving files README to document `<author>-<post id>-<n>.<ext>`.

Preserve keys typed during startup graphics detection on Unix, and stop waiting after the terminal status reply or a fixed two-second deadline.

Translate the help hint, picture capability description and mouse text-selection guidance in the full-screen client using the selected language. Use the app language for search-edit hints.

Add --cursor and stderr continuation hints to author, timeline, hashtag search, notifications and list reads, retaining --max-id as an alias. Add repeatable --exclude-author to search, timeline and list reads; exclusions count toward neither the printed limit nor skipped continuation results.

Name downloads by account, status ID and attachment number, reuse identical files, number different content with `-2`, and report `existing` in JSON. Add `--info` metadata sidecars to `download` and `author --download`. Apply the same names in the full-screen client and derive JSON file MIME types from attachment kind and URL extension.

### Fixed

- The composer counts a content warning as Mastodon and `mstdn post` do, at its written length, instead of counting an address in it as a shortened link. A draft near the limit with an address in its warning was refused only in the composer.

### Removed

Remove unused metadata fixture copies, the obsolete shell browser stub and the unused worker argument from new-post checks.

## [0.16.0] - 2026-11-29

Add mouse support for lists, tabs, columns, new post indicators and the picture viewer. A click selects an item and clicking the selected item performs its Enter action. Mouse capture is on by default and can be turned off in settings. Hold Shift to select terminal text in most terminals while capture is on.

Uses Mastodon timeline streaming with polling every 60 seconds when streaming is unavailable. New posts appear as a count in the header and stay out of the list until R loads them and selects the newest. The buffer holds 200 entries and refetches the first page after overflow. Check for new posts can be turned off in settings.

Keep several accounts on the same server in separate `accounts/<escaped-host>_<escaped-user-id>.json` files. Migrate older host files on first read without changing their token bytes, refuse symlinks and conflicting migrations, and keep private file and directory permissions. Select an account for one run with `--account` (`-a`), save the selection with `accounts --use`, or switch in the accounts screen (`A`). Logging out removes only the selected account.

Respect Mastodon status filters in timelines, threads, notifications, search and quoted posts. Hidden posts are omitted, with a placeholder for hidden quotes. Warn and blur filters fold the post behind `Filtered: <title>` and `w` reveals it. Command output omits hidden posts unless `--show-filtered` is given, prints warning titles instead of warned text, and includes filter titles in the Mastodon JSON post shape.

Use shared footer hints and media viewer chrome from terminal-kit. Search results show the back key and the actions for posts or accounts.

### Added

- Silent playback of the selected MP4/H.264 timeline video on kitty, with thumbnail restoration, a saved Inline video setting, and the `MSTDN_INLINE_VIDEO` environment override. Startup reads are bounded and cancelled when the selection changes.

### Changed

- Secondary text (authors' handles, times, hints) is drawn at least 4.5:1 against the background in every theme. Palettes whose own dim color is fainter, such as Dracula and Catppuccin Latte, have it moved toward the text color until it reaches that contrast.
- Posts cut off at the bottom of the timeline keep their avatar visible when it fits and fit pictures into the remaining space when at least two rows are available. Authors without an avatar show their initial in a block colored by their handle, or in reverse video with a monochrome theme.

- The full-screen client has a new look shared by bsky, msky, mstdn and nstr: a header bar with the client name, the tabs, a breadcrumb for an open thread or search, and the account; a rule between posts; the selected post marked by the accent bar alone; and a status bar with the view, the position and the key hints. On a narrow terminal whole hints are left out from the end, and `? help` always stays.
- The `?` help shows the picture protocol in use, which was at the right end of the status bar.

## [0.1.0] - 2026-11-29

First release of mstdn.

### Added

- `mstdn`, a Mastodon client for the terminal made of commands that read timelines, posts and accounts, save their files, and post.
- `mstdn login` logs in with OAuth: it registers mstdn on the server once (`POST /api/v1/apps`, kept in `apps/<host>.json`), opens the authorization page, and takes the code the browser brings back to a listener on 127.0.0.1, or, with `--oob`, the code pasted from the page. The code is traded with a PKCE verifier and the token is saved per server in `accounts/<host>.json` (mode 0600), never printed. `mstdn accounts` lists and switches the accounts, `mstdn logout` removes one or `--all`, and `MSTDN_TOKEN` takes a token made in the server's settings for CI jobs.
- `mstdn author`, `status` (`note`), `thread`, `profile` and `whoami` read accounts and posts, as a visitor where the server allows it; `author` takes bsky's `--filter` names and `--reposts`, and finds an account of another server with a search when logged in.
- `mstdn timeline` reads the home, local and public (federated) timelines, a page of up to 40 at a time where the `Link` header says the next one starts, and `mstdn notifications` the account's notifications.
- `mstdn search` reads a hashtag's timeline as a visitor too, and, logged in, the server's full-text search; without a login a word search is refused before anything is asked, since Mastodon answers it with nothing.
- `mstdn download` and `author --download` save a post's files (the boosted post's for a boost) as `<post ID>-<n>.<ext>`, the extension named after the type the file is served as, never over a file already there.
- `mstdn post` posts text with up to four pictures or a video, alt text, a content warning, `--sensitive`, `--visibility` and `--reply` (a post of another server is fetched first), checked against the server's own limits from `/api/v2/instance` and counted as Mastodon counts (an address as 23 characters, a remote mention as its name). Files go up without their metadata (msky's EXIF, XMP and MP4 stripping), the post waits for them to be processed, and the status is sent once with an `Idempotency-Key`. `--dry-run` sends nothing.
- A status's HTML is read back into its text for the terminal and for `--json`: paragraphs, line breaks, mentions and hashtags as written, links whole (the address after the text when the text is not it), custom emoji shortcodes, quotes, lists and preformatted text, with unit and property tests.
- A read turned away for being asked too often waits as `Retry-After` or `X-RateLimit-Reset` says, up to three times; a write is never sent again.
- The login's directions and the page the browser comes back to are in English or Japanese, by the locale.
- `--json` prints one object a line in the shape bsky and msky print (`doc/json.md`): a post's favourites are `likeCount` and its boosts `repostCount`, a boost holds the post it boosts in `repostOf`, a file's `type` is `image`, `video`, `audio` or `file`, a notification names its post in `postId` and `post`, and a write prints `{"action", "target", "id", "url", "already"}`.
- `-n 0` is a usage error (exit 1), as in bsky and msky.
- `mstdn` without a command opens a full-screen client: the home, local and federated timelines and the notifications, the next page loaded near the end, a post's thread with its replies, favourites and boosts shown at once and taken back when the server refuses them, a composer for posts and replies with a content warning and who may see it, content warnings folded until `w`, `o` and `c` for a post's address, `.` for what the keys do, the 42 themes of bsky and msky kept in `settings.json`, and `?` for the keys, in English or Japanese. A visitor reads the local and federated timelines. `q` waits up to 3 seconds for a write still on its way, and a terminal it cannot run in exits with status 2.
- The full-screen client draws pictures and video thumbnails in the lists with kitty graphics, sixel or iTerm2 images, and lists the files with their alt text in other terminals. `space` shows a post's pictures full screen and plays MP4/H.264 videos without sound, and `d` saves its files as `mstdn download` does. Pictures are cached on disk unless `MSTDN_CACHE_DIR` is `off`, and `MSTDN_GRAPHICS` picks the protocol.
- Search (`/`) opens a box for a hashtag as a visitor or posts and accounts with a login. Results replace the timeline; Esc restores its selection and scroll position without refetching. Profile (`5`) shows the account in use and its posts, and `enter` opens the profile of a post's author or of an account found.
- `A` switches between the saved accounts, and `s` opens the settings: the theme and the language, kept in `settings.json`, the language before `LC_ALL`, `LC_MESSAGES` and `LANG`.
- `f`, `M` and `B` follow, mute and block the selected post author or the profile shown, toggle those states back, and restore the previous state when the server refuses; mute and block require `y`.
- `D` deletes your own selected post after `y` confirms, removing it from the lists when the server accepts it.
- `!` reports a post or account to the current server's moderators with an optional comment; nothing is sent until `y` confirms.
- `ctrl+o` in the composer opens a file browser for up to four pictures or one video, with alt text edited using `tab` and attachments removed using `ctrl+x`; sending checks the instance limits, strips metadata and waits for uploads to finish processing.
- The selected post's thread is read ahead after 400 ms.
- `e` on your own Profile edits the name, bio, profile fields, locked, bot and discoverable settings, avatar and header, saving only changes and stripping picture metadata.
- `Q` creates quotes where the server exposes quote support, with approval chosen using `ctrl+q` where supported. Capability fields determine support; received quotes are shown on any server that supplies them, including the Akkoma and Pleroma quote format.
- Custom emoji are drawn as pictures in posts, display names, profiles and notifications on terminals with graphics, with shortcodes kept on other terminals.
- `+` adds list, hashtag, notification and search columns beside Home; `H` and `L` focus columns, `<` and `>` move them, and `x` then `y` closes one. Columns are saved per account.
- Chat (`6`) reads direct conversations, marks a conversation read when opened, and replies with direct visibility; `m` on a profile starts a direct message. Refused writes keep the message or restore the unread flag.
- Commands favourite and boost posts, take those actions back, delete posts, follow, mute and block accounts, and list their related accounts. Favourites, bookmarks and Mastodon lists can be read from the command line.
- `report` accepts a reason and comment with explicit confirmation; `chat` lists direct conversations, reads one-to-one history and sends direct posts. `search --accounts` finds accounts and `post --quote` quotes posts where the server exposes the required capability.
- JSON posts expose the quoted post ID. New commands use the common account, message and action JSON shapes; `notifications --seen` saves the newest displayed notification as read.
- The account picker adds browser OAuth login and confirmed local logout. Settings include the download folder and browser, with environment overrides preserved.
- The full-screen client displays link cards and opens their URLs with `O`, and synchronizes notification markers and unread counts with the server. A rejected read-marker save restores the unread count.
- Poll options and vote counts appear in post text; content warnings hide text and media until opened.
- Instance limits include the characters counted per URL and multipart upload limits reported by Akkoma and Pleroma.
- Local API demos, small media derived from the author's files, a kitty recording script and a PTY verification spec reproduce the README timeline with isolated account configuration.
- Unit, property, state-transition and local E2E tests, compatibility fixtures for Mastodon, GoToSocial, Akkoma and Pleroma, fuzz targets and himorime benchmarks cover protocol, terminal and command behavior.
- Release packaging scripts and workflows produce archives, checksums, signatures, provenance, build attestations and third-party license texts for this crate.

### Fixed

- Unsupported server features return exit status 5 and JSON `status: 5`, while authentication failures and missing resources remain API errors.
- Quote posts check server support before uploading or publishing, preventing older servers from silently publishing an ordinary post instead.
- Moving beyond the last loaded post while the next page is pending keeps the requested movement when the page arrives.
- Uploads exactly at the server's media size limit are accepted by local validation, and retry notices no longer overwrite the full-screen layout.
- Wide emoji keep adjacent counts aligned, and search footers follow the active search state.
