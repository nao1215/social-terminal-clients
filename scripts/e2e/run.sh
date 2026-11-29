#!/usr/bin/env bash
# Build a workspace client and run its atago suite from its crate directory.
# Usage: scripts/e2e/run.sh <package> <binary> <crate-dir> [atago args...]
set -euo pipefail

PACKAGE="$1"
BINARY="$2"
CRATE_DIR="$(cd -- "$3" && pwd)"
shift 3
WORKSPACE_ROOT="$(cd -- "$CRATE_DIR/../.." && pwd)"

if ! command -v atago >/dev/null 2>&1; then
    echo "e2e: atago is not installed. Install it from https://github.com/nao1215/atago" >&2
    echo "e2e: e.g. 'go install github.com/nao1215/atago@latest' (CI uses the release pinned in the workspace's .github/workflows/e2e.yml)" >&2
    exit 127
fi

cd "$CRATE_DIR"
echo "e2e: building $BINARY (cargo build --profile e2e --locked -p $PACKAGE)..."
build_features=()
if [[ "$BINARY" == nstr ]]; then
    build_features=(--features terminal-kit/test-support)
fi
cargo build --profile e2e --locked -p "$PACKAGE" ${build_features[@]+"${build_features[@]}"}

export PATH="$WORKSPACE_ROOT/target/e2e:$PATH"
export LANG=C.UTF-8 LC_ALL=C.UTF-8
# Kitty placeholders encode image IDs in foreground colors, so a NO_COLOR
# from the caller's shell must not reach the clients. Individual specs still
# set NO_COLOR=1 when testing text-only rendering. Unset rather than empty:
# on Windows an inherited empty NO_COLOR wins over the value a spec sets.
unset NO_COLOR
unset LC_MESSAGES
# bsky looks up a post author's PDS in the PLC directory before it saves an
# original. Specs that test this serve a mock and set BSKY_PLC_DIRECTORY;
# every other spec gets an address with no supported scheme, which fails
# before any connection, so no run reaches plc.directory or waits on a port.
export BSKY_PLC_DIRECTORY="${BSKY_PLC_DIRECTORY:-e2e-no-plc:}"

echo "e2e: $("$BINARY" --version)"
echo "e2e: $(atago --version)"
# Flags precede the path so atago's flag parser sees them.
exec atago run "$@" e2e/atago
