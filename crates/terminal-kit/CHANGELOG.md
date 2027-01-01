# Changelog

## [Unreleased]

`writes::Writes` keeps the writes a client has on their way, by the account that sent each. A write that names a target holds it for that account, so a second press waits for the first answer instead of sending the same write twice, and an answer lets it go whichever account is in use by then. `Writes::renamed` moves the writes of a login that learns its name after it starts. `Writes::targets_as` tells whether a write to a target was sent as the account given, so its answer can be shown after switching away and back.

`inflight::QuitGuard` holds back the first quit while a write is on its way, so a slow upload is not dropped, and `InFlight::busy` tells whether one is.

`notice` tells when a notice has been up long enough (`expired`, 5 seconds or 10 for an error) and holds a question until the next key answers it (`Question`, `Answer`). A question the screen cannot show, such as on a terminal too small, is not answered. `view::draw_question`, `view::draw_error` and `view::draw_too_small` draw the question box, the error box and the screen for a terminal smaller than `view::MIN_W` x `view::MIN_H`, which the clients drew each with their own copy.

`view::fits` tells whether a client draws its screen in an area, and `mouse::HitMap::area` gives the size of the frame a hit map was taken from.

## [0.21.1] - 2026-12-24

`terminal::detect_graphics_keeping_input` follows ratatui-image 12: a terminal that answers the graphics query but not the cell-size query runs as text, because the pixel size the system reports for the window is too rough to place a picture. Before, that size was used and the picture could be drawn at the wrong scale. A protocol forced by the user still applies. ratatui-image 12 names the cells of a video picture itself, so the frame writer no longer adds them.

## [0.21.0] - 2026-12-02

`chrome::panel` frames a client's main view between the header and the status bar, titled with the view, announces posts waiting to be shown in a pill on its top edge and returns the cells inside; below 50 x 12 cells it draws `chrome::rule` and returns the body unchanged. On a framed screen `chrome::new_posts` draws nothing and `chrome::status` leaves out the view's name, which the frame shows. `chrome::post` tints the selected post's background from the theme, `Post`'s author row steps the name, handle and time down in color, and `chrome::header` draws the client's badge apart from the pill of the tab shown.

## [0.20.1] - 2026-12-02

`cli::partial_env_warning` words the warning bsky and nstr print when the environment holds only part of a login: the missing variables and the ignored ones, by name only.

## [0.20.0] - 2026-12-02

`test_support::json_keys::POST` includes `links`, and `POSTED`, `DRY_RUN` and `DRAFT` list the keys of what `post` and `post --dry-run` print with `--json`.

`Images` fetches a picture that failed again after 2 seconds, doubling the wait with each failure in a row up to 30 seconds, instead of always waiting 30 seconds.

`media::metadata::strip` refuses a JPEG to be turned upright when its header claims more pixels than the image crate's default 512 MiB budget, before the decoder allocates for them.

## [0.19.0] - 2026-12-01

`paging` reads searches that page by offset (`by_offset`, `next_offset`), shared by mstdn and msky.

## [0.18.0] - 2026-12-01

The video player sends a kitty picture at the video's own size when it is smaller than its box and names the box's cells on the virtual placement (`c=` and `r=`, added as the frame is written), so kitty scales it.

## [0.17.1] - 2026-11-30

No changes.

## [0.17.0] - 2026-11-30

Add `test_support::keys::common_keys_contract` and a small client adapter trait to check shared full-screen navigation, menu dismissal, quit and text input across logged-in and visitor states.

Add `download::detect_download_format` for byte-first extension selection with one allow-listed MIME fallback, `download::save_download` for bounded prefix inspection and streaming saves, and `download::download_mime` for attachment metadata. Return HTTP Content-Type with bounded transfer bodies and provide a shared download naming contract for the four clients.

Add `output::usage_error` so all four clients preserve clap’s suggestions and direct usage errors to the relevant subcommand’s help.

Add `terminal::detect_graphics_keeping_input` for Unix startup queries with one two-second deadline and no surviving stdin reader. Replay supported keys through `events::Input` on the calling thread; keep `detect_graphics` and the Windows query path unchanged.

Add Browser::open_file for choosing one regular file of any type, with hidden entries visible, no multi-selection and no image preview; media attachment browsing keeps its existing behavior.

- Add `download` for collision-safe file creation, bounded streaming copies, syncing and partial-file cleanup with structured errors. On Windows a name a folder holds counts as taken, where the clients used to stop with "Access is denied".

- Remove `view::hint_lines`, `view::search_result_hints`, `view::tab_line`, `view::draw_status_line` and `events::Input::drain`, which no client calls, and keep 26 functions and methods no client calls inside the crate (`accounts::check_path`, `accounts::private_dir`, `i18n::fill`, `post::draw`, `scale::thumbnail`, `theme::palette`, `view::help_lines` and others listed in `public-api.txt`).
- Add `test_support::json_keys`, the `--json` key lists the clients' tests check their output against, which moved from `doc/json_keys.rs`.
- `new_posts::websocket` bounds the connection and the TLS and WebSocket handshakes to 10 seconds each, so a stream whose server accepts and then says nothing ends instead of holding its thread.

### Removed

Remove the unused `download::create_unique_file` API and its legacy naming helpers. Keep collision, short writes, sync and cleanup regression coverage on `download::save_file`; cleanup errors identify the temporary path left behind, and missing temporary files preserve the original failure. Remove the unused shared translation for `Esc back to timeline` and check shared keys against production source.

## [0.16.0] - 2026-11-29

- Share footer hints, media viewer chrome, inline video scheduling and mouse input across the clients.
- Join the repository release version shared by all four clients.
