#!/usr/bin/env python3
"""Lints the crates' source may not switch off.

clippy -D warnings fails on dead code, an unused import, a `pub` no other
crate reaches (unreachable_pub) and, in terminal-kit, an undocumented item
(missing_docs). An `allow` or `expect` of one of them in crates/*/src would
let it back in without a word, so it fails here. Code nothing uses is
removed; code only tests use goes under #[cfg(test)]. The fuzz targets
include source files by path and use a part of each, so fuzz/ is left out.

Usage: source.py   (exit status 1 with each place on stderr)
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ATTRIBUTE = re.compile(r"#!?\[")
LEVEL = re.compile(r"\b(?:allow|expect)\s*\(")
STRING = re.compile(r'"(?:[^"\\]|\\.)*"')
GUARDED = {"dead_code", "unused", "unused_imports", "unused_variables", "unused_mut", "unreachable_pub", "missing_docs", "unused_crate_dependencies"}


def closing(text, start, open_, close):
    """The index just past the bracket that closes the one before `start`."""
    depth = 1
    i = start
    while i < len(text) and depth:
        if text[i] == '"':
            m = STRING.match(text, i)
            i = m.end() if m else i + 1
            continue
        depth += {open_: 1, close: -1}.get(text[i], 0)
        i += 1
    return i


def silenced(text):
    """(line, lint) for every lint an attribute allows or expects, however it is
    spread over lines and inside cfg_attr."""
    for m in ATTRIBUTE.finditer(text):
        end = closing(text, m.end(), "[", "]")
        # Blank string contents in place, so a reason or a doc text naming a
        # lint is not read as one and offsets still give the right line.
        body = STRING.sub(lambda s: re.sub(r"[^\n]", " ", s.group()), text[m.end():end - 1])
        for level in LEVEL.finditer(body):
            stop = closing(body, level.end(), "(", ")")
            args = body[level.end():stop - 1]
            line = text.count("\n", 0, m.start() + level.start()) + 1
            for name in re.split(r"[,=\s]+", args):
                if name.strip() in GUARDED:
                    yield line, name.strip()


def main():
    errors = []
    for src in sorted(ROOT.glob("crates/*/src/**/*.rs")):
        for n, name in silenced(src.read_text(encoding="utf-8")):
            errors.append(f"{src.relative_to(ROOT).as_posix()}:{n}: {name} is not switched off; remove what nothing uses, or keep test-only code under #[cfg(test)]")
    for e in errors:
        print(f"error: source: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
