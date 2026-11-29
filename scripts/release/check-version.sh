#!/usr/bin/env bash
# Check the repository tag, all five packages, lockfile, changelogs and compiler.
# usage: check-version.sh <tag> <pinned toolchain> [repository root]
set -euo pipefail
exec python3 "$(dirname "$0")/check-version.py" "$@"
