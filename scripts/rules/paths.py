#!/usr/bin/env python3
"""Paths the workflows and the mutation settings name must exist.

A file moved into terminal-kit left its old path in .cargo/mutants.toml and
in the fuzz-build watch lists of rust.yml, so mutation testing skipped the
parser and the fuzz build stopped running when it changed. This fails on a
named path that is gone, and on a source a fuzz target includes (#[path],
directly or through a file it includes) that its client's watch list misses.

Usage: paths.py   (exit status 1 with each place on stderr)
"""

import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
INCLUDE = re.compile(r'#\[path\s*=\s*"([^"]+)"\]')


def watch_lists(workflow):
    """{fuzz dir: [watched path]} from the fuzz-build matrix."""
    lists = {}
    entry = None
    lines = workflow.splitlines()
    for i, line in enumerate(lines):
        m = re.match(r"\s+dir:\s*(\S+)", line)
        if m:
            entry = lists.setdefault(m.group(1), [])
        if entry is not None and re.match(r"\s+watched:\s*>-", line):
            for item in lines[i + 1:]:
                if not re.match(r"\s{14}\S", item):
                    break
                entry.append(item.strip())
    return lists


def included(path, seen):
    """Every source path a file pulls in by #[path], followed through those files."""
    for rel in INCLUDE.findall(path.read_text(encoding="utf-8")):
        # rustc reads a #[path] in a non-mod.rs file from the file's own directory.
        target = (path.parent / rel).resolve()
        if target.is_file() and target not in seen:
            seen.add(target)
            included(target, seen)
    return seen


def covered(path, watched):
    rel = path.relative_to(ROOT).as_posix()
    return any(rel == w or (w.endswith("/") and rel.startswith(w)) for w in watched)


def main():
    errors = []
    mutants = tomllib.loads((ROOT / ".cargo/mutants.toml").read_text(encoding="utf-8"))
    for glob in mutants.get("examine_globs", []):
        if not any(ROOT.glob(glob)):
            errors.append(f".cargo/mutants.toml: {glob} matches no file")
    workflow = (ROOT / ".github/workflows/rust.yml").read_text(encoding="utf-8")
    for fuzz, watched in watch_lists(workflow).items():
        for w in watched:
            if not (ROOT / w).exists():
                errors.append(f".github/workflows/rust.yml: {w} in the {fuzz} watch list does not exist")
        for target in sorted((ROOT / fuzz).glob("fuzz_targets/*.rs")):
            for source in sorted(included(target, set())):
                if ROOT in source.parents and not covered(source, watched):
                    errors.append(f".github/workflows/rust.yml: {target.relative_to(ROOT).as_posix()} includes {source.relative_to(ROOT).as_posix()}, which the {fuzz} watch list misses")
    for e in errors:
        print(f"error: paths: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
