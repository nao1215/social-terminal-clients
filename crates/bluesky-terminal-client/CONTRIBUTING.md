# Contributing to bsky

bsky lives in `crates/bluesky-terminal-client` of the [social-terminal-clients](../../README.md) workspace, beside msky and the shared crate `crates/terminal-kit`. The commands below run in this directory unless they say otherwise; the workflows, `deny.toml`, `about.toml`, `.cargo/mutants.toml` and `scripts/` are the workspace's, at the repository root. The repository's [CONTRIBUTING.md](../../CONTRIBUTING.md) covers the workspace, and msky has [its own](../misskey-terminal-client/CONTRIBUTING.md).

## Prerequisites

- Rust stable (`rustup default stable`); the minimum supported version is the `rust-version` in `Cargo.toml`
- [just](https://github.com/casey/just) (`cargo install just`)
- [atago](https://github.com/nao1215/atago) for the end-to-end suite (`go install github.com/nao1215/atago@v0.31.0`)
- [himorime](https://github.com/nao1215/himorime) and python3 for the benchmarks (`go install github.com/nao1215/himorime@latest`)

## Checks

```sh
just test        # unit tests
just lint        # clippy with warnings as errors
just fmt-check   # formatting
just doc         # rustdoc with warnings as errors
just e2e         # end-to-end suite
just deny        # dependency advisories and licenses (needs cargo-deny)
just bench       # performance with himorime (see bench/README.md)
just coverage    # line coverage of the workspace's unit tests and both E2E suites together (needs cargo-llvm-cov)
just fuzz <target> -max_total_time=60   # one fuzz target (needs nightly and cargo-fuzz)
just release-test                       # the release scripts, without a tag
```

`just ci` runs the first five.

## End-to-end tests

The suite lives in `e2e/atago/*.atago.yaml` and runs with `e2e/run.sh`, which builds the binary with the workspace's `e2e` profile (the release optimizations without link-time optimization) and puts it first on `PATH`. It needs no account and no network:

- The Bluesky PDS is an atago mock server. Each scenario declares the XRPC routes it needs and asserts what bsky sent (`mock:` with `body:`, `header:`, and `query:`).
- The terminal is an atago pseudo-terminal. `graphics: kitty` makes it answer like a terminal that draws images, and `screen.images` asserts what bsky drew, down to the pixels. Leaving `graphics` out is how a terminal without image support is tested.
- The session file is written with a `fixture:` step, and `changes:` and `file:` assert what bsky wrote to disk.

The suite runs on Linux, macOS, and Windows (on Windows atago draws `graphics: kitty` through the OpenConsole it ships). Skip a platform only for a reason written in a comment on the scenario, such as a stand-in program that only runs there (write the other platform's version as a scenario with `only:`).

Write a scenario for every behavior you add or change, including how it fails. Wait for the screen with `expect_screen` before sending the next key, and send a key after `Esc` only once the screen has changed, or the terminal reads the pair as `Alt` plus the key.

## Benchmarks

`bench/himorime.yaml` measures start-up, the commands, and the client from start to its first post, against a stand-in server. Every pull request is compared with its base by the workspace's `.github/workflows/bench.yml`; see [bench/README.md](bench/README.md).

## Fuzzing

`fuzz/` holds cargo-fuzz targets for the parsers that read untrusted input: `hls_demux` (the MPEG-TS demuxer), `hls_playlist` (playlists and URL resolution), `facets_detect` (links, mentions, and tags in a post), and `og_parse` (a page's link card). Each checks properties, not only that nothing panics: the demuxer gives the same frames however the stream is split, a chosen variant is one the playlist lists, facet ranges fall on character boundaries without overlapping, and a card's picture is a web address.

bsky has no library target, so a target includes the file it tests with `#[path = "../../src/..."] mod ...;`. Only a file that uses nothing else from the crate can be included that way; keep `src/hls.rs` and `src/api/facets.rs` free of `use crate::`.

Fuzzing needs nightly and cargo-fuzz (`rustup toolchain install nightly`, `cargo install --locked cargo-fuzz`). `just fuzz hls_demux -max_total_time=60` runs one target; new inputs go to the ignored `fuzz/work/`, and `fuzz/corpus/<target>/` holds the committed seeds. Pull requests that touch those files or `fuzz/` build the targets and run each over its seeds (the workspace's `rust.yml`); `fuzz.yml` explores every night. When it finds a crash, add the input to `fuzz/corpus/<target>/` and to a unit test before fixing it.

## Screenshots

The pictures in the README are recorded with `doc/record-demo.sh` (kitty, xdotool and ffmpeg on X11). The chat, accounts and columns pictures use `doc/demo-server.py`, a stand-in server with made-up accounts, so no real account's messages are shown.

## Code style

- Comments and documentation in English, explaining why rather than what.
- Errors reach the user as `error:` plus, when there is a next step, `hint:`, with the exit code of their class (see `src/error.rs`).
- The client is what `bsky` opens, and its behavior belongs in keys, not flags. The commands (`bsky timeline`, `bsky post`...) are for scripts: each is one thing a script needs from Bluesky, lives in `src/cli`, calls the same API, account and post code as the client, supports `--json`, and comes with an E2E scenario in `e2e/atago/` (most are in `cli.atago.yaml`). A command that only repeats a key of the client without being useful to a script does not belong.

## Commits and pull requests

Commit messages follow [Conventional Commits](https://www.conventionalcommits.org/). Pull requests describe the change and how it was tested.

## Releasing

One repository tag, `vX.Y.Z`, releases bsky, msky, mstdn, nstr and terminal-kit together through `.github/workflows/release.yml`. Version 0.16.0 continues bsky's version sequence. Existing tags remain unchanged; do not create client-specific tags.

1. In one pull request, bump all five package versions and every client's path and version dependency on terminal-kit, including development dependencies, then update Cargo.lock. Every crate is bumped even when it has no changes.
2. Move each crate's Unreleased entries into `## [X.Y.Z] - YYYY-MM-DD`, leaving an empty `## [Unreleased]`. Use `No changes` when there are no entries. Add the root CHANGELOG section with all five versions, a short list or `No changes` for every client, and links to the crate changelogs. The root section becomes the GitHub Release text.
3. Run `just release-test` and `just rules`. `scripts/release/check-version.sh vX.Y.Z 1.100.0` checks the tag, all manifests and terminal-kit dependencies, Cargo.lock, all changelogs and the compiler pin.
4. After merging, tag the merge commit with `git tag vX.Y.Z` and push that tag with `git push origin vX.Y.Z`.

The workflow builds all four clients for every target in `.github/release-targets.json` with the pinned compiler and no build cache. It packs reproducible `<bin>-vX.Y.Z-<target>` archives, checks the glibc ceiling, generates license texts and SBOMs, signs checksums with cosign, and attaches GitHub attestations and SLSA provenance. It verifies the release before publishing terminal-kit followed by bsky, msky, mstdn and nstr to crates.io, skipping versions already published, and updates all four formulas in nao1215/homebrew-tap.

A version with a prerelease suffix, such as `v0.16.0-rc.1`, creates a GitHub prerelease and skips crates.io and Homebrew. Crates.io uses `CARGO_REGISTRY_TOKEN` when configured, otherwise trusted publishing. The first publication requires the token. Homebrew updates require `HOMEBREW_TAP_GITHUB_TOKEN`.
