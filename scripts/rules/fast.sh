#!/usr/bin/env bash
#
# fast.sh runs the rules that need no build, in about a second: how the
# READMEs, CHANGELOGs and doc/ are written (docs.py), feature coverage in
# website sections (docs_features.py), no lint switched off
# in the crates' source (source.py), the paths the workflows and the
# mutation settings name (paths.py), unused fixtures (fixtures.py), and that a commit
# carries no co-author or session trailer (trailers.py).
# A hook can call it before every commit; CI runs the same scripts.
#
# Usage: scripts/rules/fast.sh [COMMIT_MESSAGE_FILE]
# Exit status 0 when every rule holds; otherwise 1, with each broken rule
# on its own line on stderr.
set -uo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
status=0

python3 "$SCRIPT_DIR/docs.py" || status=1
python3 "$SCRIPT_DIR/docs_features.py" --committed || status=1
python3 "$SCRIPT_DIR/source.py" || status=1
python3 "$SCRIPT_DIR/shared_cli.py" || status=1
python3 "$SCRIPT_DIR/function_length.py" || status=1
python3 "$SCRIPT_DIR/layers.py" || status=1
python3 "$SCRIPT_DIR/public_api_consumers.py" || status=1
python3 "$SCRIPT_DIR/fixtures.py" || status=1
python3 "$SCRIPT_DIR/paths.py" || status=1
python3 "$SCRIPT_DIR/../test_download_counts.py" || status=1
python3 "$SCRIPT_DIR/../release/test_version.py" || status=1
version="$(python3 -c 'import tomllib; print(tomllib.load(open("crates/terminal-kit/Cargo.toml", "rb"))["package"]["version"])')"
pin="$(sed -n 's/^  RUST_TOOLCHAIN: "\([^"]*\)"/\1/p' .github/workflows/release.yml)"
"$SCRIPT_DIR/../release/check-version.sh" "v${version}" "${pin}" || status=1
if [ $# -ge 1 ]; then
	python3 "$SCRIPT_DIR/trailers.py" "$1" || status=1
fi
exit "$status"
