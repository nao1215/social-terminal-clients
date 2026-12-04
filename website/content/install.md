---
title: Install
description: Install bsky, msky, mstdn and nstr with Homebrew, Scoop, Cargo, cargo-binstall, the AUR or a release archive, and verify a release.
---

## Homebrew

```sh
brew install nao1215/tap/bsky nao1215/tap/msky nao1215/tap/mstdn nao1215/tap/nstr
```

## Scoop (Windows)

```sh
scoop bucket add nao1215 https://github.com/nao1215/scoop-bucket
```

```sh
scoop install bsky msky mstdn nstr
```

## Cargo

Rust 1.90 or later:

```sh
cargo install --locked bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

With cargo-binstall, which fetches a release binary:

```sh
cargo binstall bluesky-terminal-client misskey-terminal-client mastodon-terminal-client nostr-terminal-client
```

| Client | Crate |
|---|---|
| bsky | [bluesky-terminal-client](https://crates.io/crates/bluesky-terminal-client) |
| msky | [misskey-terminal-client](https://crates.io/crates/misskey-terminal-client) |
| mstdn | [mastodon-terminal-client](https://crates.io/crates/mastodon-terminal-client) |
| nstr | [nostr-terminal-client](https://crates.io/crates/nostr-terminal-client) |

## Arch Linux (AUR)

The [social-terminal-clients-bin](https://aur.archlinux.org/packages/social-terminal-clients-bin) package installs the release binaries of bsky, msky, mstdn and nstr. It is community-maintained by [Dominiquini](https://github.com/Dominiquini), not by this project, so a new release can reach it later than Homebrew and crates.io. With an AUR helper such as yay:

```sh
yay -S social-terminal-clients-bin
```

## Release archives

The [releases page](https://github.com/nao1215/social-terminal-clients/releases) has archives for Linux, macOS and Windows, named like `mstdn-v0.21.0-x86_64-unknown-linux-gnu.tar.gz`, and `mstdn-v0.21.0-THIRD_PARTY_LICENSES.html` with the license texts of the crates in each binary.

## Verifying a release

Run these in the directory with the downloaded files, here for v0.21.0 and the mstdn Linux archive:

```sh
sha256sum --ignore-missing --check checksums.txt
```

```sh
cosign verify-blob --bundle checksums.txt.sigstore.json --certificate-identity "https://github.com/nao1215/social-terminal-clients/.github/workflows/release.yml@refs/tags/v0.21.0" --certificate-oidc-issuer https://token.actions.githubusercontent.com checksums.txt
```

```sh
slsa-verifier verify-artifact mstdn-v0.21.0-x86_64-unknown-linux-gnu.tar.gz --provenance-path v0.21.0.intoto.jsonl --source-uri github.com/nao1215/social-terminal-clients --source-tag v0.21.0
```

```sh
gh attestation verify mstdn-v0.21.0-x86_64-unknown-linux-gnu.tar.gz --repo nao1215/social-terminal-clients
```
