# Contributing to msky

msky lives in `crates/misskey-terminal-client` of the [social-terminal-clients](../../README.md) workspace, beside bsky and the shared crate `crates/terminal-kit`. The commands below run in this directory unless they say otherwise; the workflows, `deny.toml`, `about.toml`, `.cargo/mutants.toml` and `scripts/` are the workspace's, at the repository root. The repository's [CONTRIBUTING.md](../../CONTRIBUTING.md) covers the workspace, and bsky has [its own](../bluesky-terminal-client/CONTRIBUTING.md).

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

- The Misskey server is an atago mock server. Each scenario declares the API routes it needs (`POST /api/<endpoint>`), points msky at it with `--host ${api.url}` or `MSKY_HOST`, and asserts what msky sent (`mock:` with `body:` and `count:`).
- The files a note carries are served by the same mock from `e2e/atago/testdata`, and `dir:` and `file:` assert what msky saved.

The suite runs on Linux, macOS, and Windows, in the workspace's `.github/workflows/e2e.yml` beside bsky's. Skip a platform only for a reason written in a comment on the scenario.

Write a scenario for every behavior you add or change, including how it fails. Do not point a scenario at a real server.

## Benchmarks

`bench/himorime.yaml` measures start-up, the commands, and the client from start to its first note, against a stand-in server. Every pull request is compared with its base by the workspace's `.github/workflows/bench.yml`; see [bench/README.md](bench/README.md).

## Fuzzing

`fuzz/` holds cargo-fuzz targets for the code that reads untrusted input: `mfm_links` (the links in a note's MFM, its plain text, and silencing its links), `metadata_strip` (taking the metadata off a file before it is uploaded), `mp4_track` (the video track of an MP4 a note carries), and `note_json` (a server's notes, accounts and notifications). Each checks properties, not only that nothing panics: links fall on character boundaries without overlapping and a silenced note gets no preview, a stripped video keeps its length and a second pass changes nothing, every sample of a track is Annex B, and an answer reads the same from its bytes as from its JSON value.

msky has no library target, so a target includes the file it tests with `#[path = "../../src/..."] mod ...;`. Only a file that uses nothing else from the crate can be included that way (`src/metadata.rs` uses `crate::error`, which the target includes beside it); keep `src/mfm.rs`, `src/metadata.rs`, `src/error.rs`, `src/tui/mp4.rs` and `src/api/types.rs` free of other `use crate::`.

Fuzzing needs nightly and cargo-fuzz (`rustup toolchain install nightly`, `cargo install --locked cargo-fuzz`). `just fuzz mp4_track -max_total_time=60` runs one target; new inputs go to the ignored `fuzz/work/`, and `fuzz/corpus/<target>/` holds the committed seeds. Pull requests that touch those files or `fuzz/` build the targets and run each over its seeds (the workspace's `rust.yml`); `fuzz.yml` explores every night. When it finds a crash, add the input to `fuzz/corpus/<target>/` and to a unit test before fixing it.

## Properties

`src/properties.rs` checks properties on generated text with proptest: wrapped lines fit their width and keep every character, a cut is the start of the text, the text field stays whole whatever is typed or pasted, and silencing a note's links leaves none with a preview and the same text to read. `cargo test` runs them with 256 cases each; the workspace's `.github/workflows/nightly-property.yml` runs them each night with 500,000 (`PROPTEST_CASES=500000 cargo test --release --bin msky properties` does the same here). When one fails, add the smallest input it prints as a unit test next to the code it breaks before fixing it.

## Mutation testing

The workspace's `.github/workflows/mutation.yml` runs [cargo-mutants](https://mutants.rs) over the files `.cargo/mutants.toml` names in bsky, msky and terminal-kit: on a pull request over the lines it changes, and every week over all of them in shards. A mutant changes one operator, constant or return value; it is caught when a unit test fails. Until the clients are released the score is a report only: the job summary lists the score and the mutants missed, and no run fails. Add the test that catches a missed one. `just mutants` checks your own change before you push.

## Code style

- Comments and documentation in English, explaining why rather than what.
- Errors reach the user as `error:` plus, when there is a next step, `hint:`, with the exit code of their class (see `src/error.rs`).
- Each command lives in `src/cli`, calls the API through `src/api`, supports `--json` with the one note shape of `src/cli/format.rs`, and comes with an E2E scenario in `e2e/atago/`.
- Text others wrote goes through `src/text.rs` before it reaches the terminal.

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
