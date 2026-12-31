# Contributing

This repository is a Cargo workspace of four clients and the library they share, each a crate in `crates/`: bsky (`bluesky-terminal-client`), msky (`misskey-terminal-client`), mstdn (`mastodon-terminal-client`), nstr (`nostr-terminal-client`) and `terminal-kit`, which holds the terminal drawing, input, media and storage code every client uses. bsky and msky also have a CONTRIBUTING.md of their own for their benchmarks and fuzz targets:

- bsky: [crates/bluesky-terminal-client/CONTRIBUTING.md](crates/bluesky-terminal-client/CONTRIBUTING.md)
- msky: [crates/misskey-terminal-client/CONTRIBUTING.md](crates/misskey-terminal-client/CONTRIBUTING.md)

The workflows, `deny.toml`, `about.toml`, `clippy.toml`, `.cargo/mutants.toml` and `scripts/` are shared by the workspace and stay at the repository root.

## Prerequisites

- Rust stable (`rustup default stable`); the minimum supported version is the `rust-version` in each crate's `Cargo.toml`
- [just](https://github.com/casey/just) (`cargo install just`)
- [atago](https://github.com/nao1215/atago) for the end-to-end suites (`go install github.com/nao1215/atago@latest`)
- [himorime](https://github.com/nao1215/himorime) and python3 for the benchmarks (`go install github.com/nao1215/himorime@latest`)

## Checks

At the repository root, these act on the whole workspace:

```sh
just test        # unit tests of every crate
just lint        # clippy with warnings as errors
just fmt-check   # formatting
just doc         # rustdoc with warnings as errors
just e2e         # every end-to-end suite (just e2e-bsky, just e2e-msky, just e2e-mstdn, just e2e-nstr for one)
just deny        # dependency advisories and licenses (needs cargo-deny)
just coverage    # line coverage of the unit tests and every E2E suite together (needs cargo-llvm-cov)
just release-test  # the release scripts, without a tag
```

`just ci` runs the first five and `just rules`.

## Rules checked by machine

`just rules` runs what `.github/workflows/rules.yml` checks on every pull request. Each script is in `scripts/rules/` and says at its top what it checks and why.

| Rule | Script | When it fails | How to make an exception |
|---|---|---|---|
| No bold, one line per English paragraph, in READMEs, CHANGELOGs, doc/ and website/content/ | `docs.py` | `**` outside code, or a paragraph broken over lines | none |
| A README or website page says what exists now | `docs.py` | "coming soon", "planned", "not yet", "same as" and the like in a README or website page (a CHANGELOG's Unreleased is left alone) | none |
| The root README sends the reader to the website for details | `docs.py` | a link from it to a crate's README or a doc/ page outside the testing evidence | `doc/e2e/` and `doc/compat.md` are allowed |
| No co-author or session trailers | `trailers.py` | `Co-Authored-By` (a bot's own excepted), `Claude-Session` or a claude.ai/code link in a commit or the PR description | none |
| No lint switched off | `source.py` | `allow` or `expect` of dead_code, unused, unreachable_pub or missing_docs in crates/*/src, over several lines or inside `cfg_attr` too | none: remove the code, or keep test-only code under `#[cfg(test)]` |
| Unused function parameters have a reason | `source.py` | an underscore parameter in a non-trait function has no reason | an adjacent `// unused-parameter: reason` comment; cfg-specific variants are exempt |
| Every fixture has a consumer | `fixtures.py` | a file under a crate testdata directory has no resolved source or spec reference | an exact entry with consumer and reason in `scripts/rules/fixtures.toml` for dynamic paths or provenance documents; fuzz corpora are excluded |
| Named paths exist | `paths.py` | a path in `.cargo/mutants.toml` or a fuzz-build watch list of `rust.yml` that is gone, or a source a fuzz target includes that its watch list misses | none |
| No dependency left unused | cargo-machete | a dependency no code uses | none |
| No new copy or increased duplicate budget | `duplicates.py` | a new clone, increased count or duplicated lines, stale fingerprint, or missing clone reason | remove copies and lower `duplicates.toml` limits; `--update` only removes fingerprints |
| terminal-kit's API changes only on purpose | `public_api.sh` | what terminal-kit lets other crates reach is not `crates/terminal-kit/public-api.txt` | `scripts/rules/public_api.sh --update`, with the reason a client needs it in the PR |
| Every command and flag is listed | `cli.py` | `doc/cli-surface/<client>.txt` is not what `--help` says, or the source hides a command or flag from `--help` | `python3 scripts/rules/cli.py --update surface` |
| A command or flag is added for a use | `cli.py` | an entry added to `doc/cli-surface/<client>.txt` without its `usecase` and `without` in `doc/cli-surface/usecases.toml` | none: say who uses it and what happens without it, or leave it out |
| Generated E2E pages match their specs | `e2e_docs.py` | the latest atago release produces different pages or the tree contains missing or obsolete files | `just e2e-docs` |
| Shared CLI options use shared argument groups | `shared_cli.py` | a client declares limit, output or info itself | none: flatten terminal-kit cli groups |
| Shared commands keep their option contracts | `cli.py parity` | a shared command, short option or value arity differs from `scripts/rules/cli-parity.toml` | an exact client and path exception with a protocol reason |
| Every command has an E2E spec | `cli.py` | no atago spec in the crate's `e2e/atago/` runs a command, or a client with a full-screen client has no pty spec for it | an entry in `scripts/rules/e2e-allow.toml` with the reason |

`duplicates.py` fails on a new clone, a clone that appears more often, a clone count or duplicated line count above the limits in `scripts/rules/duplicates.toml`, a fingerprint that no longer matches, and a fingerprint without owner, reason or removal condition. On failure it prints every clone location. After removing a copy, run `python3 scripts/rules/duplicates.py --update`, delete its entry from `duplicates.toml` and lower the limits to the new counts. `--update` only removes fingerprints and never accepts a new clone. The thresholds stay at 10 lines and 100 tokens.

`function_length.py` counts the lines from `fn` to the closing brace, comments and tests included. It fails when a function longer than 200 lines is not in `scripts/rules/function-length.toml`, when a listed function grows past its count, and on an entry whose function is gone or now short. `--inventory` prints the current counts. Lower or remove entries; do not raise them.

`public_api_consumers.py`, which `public_api.sh` also runs, fails when a public terminal-kit item is used by no client's product code and has no reason in `scripts/rules/public-api-consumers.toml`, and on a reason whose item is now used or removed. It reads source text, so it follows aliases and re-exports but not type inference or macros; list items reached only that way with the reason.

`layers.py` fails when App or view code builds an HTTP or relay client. `scripts/rules/layers.toml` lists today's references with their counts and reasons, including the arrivals setup. Remove an entry when its reference goes away; do not add entries for new references.

`architecture/tests/architecture.rs` runs with `cargo test` (on Linux) and checks the shipped code with [ArchUnitRust](https://crates.io/crates/archunit). In each client the API client (`api/`) and the settings (`config.rs`) depend on neither the command line (`cli/`, or `commands.rs` in nstr) nor the full screen (`tui/`), and those two do not depend on each other. A struct may hold 12 fields and have 16 methods that take `self`, counted over every `impl` of it in its crate; a record in `api/types.rs` or `config.rs` may hold 32 fields. The structs over these limits today are in `CEILINGS` with their numbers, and the full screen that still uses the command line, the settings that still name a full-screen type, and the free functions that take one of the large structs by `&mut` are listed too. These lists only go down: when a struct shrinks the test asks for its new numbers, and new state or behaviour gets an owner of its own instead of a higher number.

The workspace lints follow Rosier's. Besides the ones that keep a panic or a swallowed error out of shipped code, `unsafe_code`, `allow_attributes` (a silenced lint is `#[expect(..., reason = "...")]`), `wildcard_imports`, `semicolon_if_nothing_returned`, `uninlined_format_args`, `map_unwrap_or` and `cast_lossless` are on, and clippy runs with warnings as errors.

`models/ledger.qnt` is a [Quint](https://quint-lang.org/) model of the requests the full screen of bsky, msky and mstdn sends. The spinner counts the reads and opened read-ahead threads of the account in use and the writes of any account, and a write holds its target for the account that sent it until its answer comes, whichever account is in use by then. It says how they should behave, not how the code did. `scripts/quint_models.py` simulates it with a fixed seed, checks every step against its invariant and writes the traces to `crates/terminal-kit/src/test_support/ledger.json`, which ships with terminal-kit's `test-support` feature so a published client's tests find them too. Each client's `ledger_replay` test plays those traces into its App and fails at the first step where the App sends, refuses or counts something else. After changing the model, run `npm ci --prefix models` once and then `python3 scripts/quint_models.py`; the Rules workflow fails when the saved traces are stale, and the nightly workflow checks the model with Apalache (`--verify`, which needs Java 21).

The workspace also turns on `unused_crate_dependencies`. Fix an unused dependency by moving it to the right section (build, dev or target-specific) or removing it, not by allowing the lint.

`terminal-kit` also denies `missing_docs`, so clippy fails on an undocumented public item. `just rules-update` writes the CLI and API lists again and removes vanished duplicate fingerprints, and the pull request explains each line it changes. `scripts/rules/fast.sh [COMMIT_MESSAGE_FILE]` runs the rules that need no build, for a hook before a commit.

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

To check a local atago fix before its release, set `STC_E2E_DOCS_ATAGO_VERSION` to its exact `atago version` output when running `just e2e-docs` or `just rules`. Without this explicit override, documentation generation accepts only a released atago; CI uses the latest release.

## AI assistants

You may use an LLM to write a contribution. Do not add a `Co-authored-by:` trailer or a "Generated with" line for an AI tool. A pull request that has one is closed, because it shows this file was not read.
