#!/usr/bin/env python3
"""Lints the crates' source may not switch off.

clippy -D warnings fails on dead code, an unused import, a `pub` no other
crate reaches (unreachable_pub) and, in terminal-kit, an undocumented item
(missing_docs). An `allow` or `expect` of one of them in crates/*/src would
let it back in without a word, so it fails here. Code nothing uses is
removed; code only tests use goes under #[cfg(test)]. The fuzz targets
include source files by path and use a part of each, so fuzz/ is left out.

Non-trait functions must explain underscore parameters with an adjacent
// unused-parameter: reason comment, unless they are cfg-specific variants.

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


def rust_code(text, keep_strings=False):
    """Blank comments and Rust literals without changing offsets or line numbers."""
    token = re.compile(r"""//[^\n]*|/\*|(?:b?r)(#*)"|b?"|b?'(?:[^'\\]|\\.)'""")
    out = list(text)
    pos = 0
    while match := token.search(text, pos):
        start, end = match.span()
        comment = match[0].startswith(("//", "/*"))
        if match[0] == "/*":
            depth = 1
            while depth and end < len(text):
                nested = re.search(r"/\*|\*/", text[end:])
                if not nested:
                    end = len(text)
                    break
                end += nested.end()
                depth += 1 if nested[0] == "/*" else -1
        elif match[1] is not None:
            stop = text.find('"' + match[1], end)
            end = len(text) if stop < 0 else stop + 1 + len(match[1])
        elif match[0].endswith('"'):
            string = STRING.match(text, end - 1)
            end = string.end() if string else end
        if comment or not keep_strings:
            out[start:end] = ["\n" if c == "\n" else " " for c in text[start:end]]
        pos = end
    return "".join(out)


def unused_parameters(text):
    """Require `// unused-parameter: reason` on non-trait function parameters.

    Cfg-specific variants with the same function name are exempt. cfg(test)
    alone is not a variant. Strings, comments and local bindings are ignored.
    """
    code = rust_code(text)
    functions = list(re.finditer(r"\bfn\s+(\w+)(?:\s*<[^{};]*?>)?\s*\(", code))
    for fn in functions:
        end = closing(code, fn.end(), "(", ")")
        parameters = list(re.finditer(r"(?<!\w)(_[a-zA-Z0-9_]*)\s*:", code[fn.end():end - 1]))
        if not parameters:
            continue
        # Find the enclosing blocks and their headers. A trait impl's direct
        # methods are exempt; an inherent impl and a nested function are not.
        stack = []
        boundary = 0
        for token in re.finditer(r"[{};]", code[:fn.start()]):
            if token[0] == "{":
                stack.append(code[boundary:token.start()])
            elif token[0] == "}" and stack:
                stack.pop()
            boundary = token.end()
        header = stack[-1] if stack else ""
        if re.search(r"\btrait\b|\bimpl\b[^{}]*\bfor\b", header):
            continue
        prefix = text[boundary:fn.start()]
        if re.search(r"//\s*unused-parameter:\s*\S[^\n]*", prefix):
            continue
        cfg = re.search(r"#\[cfg\(([^\]]+)\)\]", code[boundary:fn.start()])
        if cfg and not re.search(r"\btest\b", cfg[1]) and sum(f[1] == fn[1] for f in functions) > 1:
            continue
        for param in parameters:
            offset = fn.end() + param.start()
            yield text.count("\n", 0, offset) + 1, param[1]


def main():
    errors = []
    for src in sorted(ROOT.glob("crates/*/src/**/*.rs")):
        text = src.read_text(encoding="utf-8")
        for n, name in unused_parameters(text):
            errors.append(f"{src.relative_to(ROOT).as_posix()}:{n}: {name} needs an unused-parameter reason comment or removal")
        for n, name in silenced(text):
            errors.append(f"{src.relative_to(ROOT).as_posix()}:{n}: {name} is not switched off; remove what nothing uses, or keep test-only code under #[cfg(test)]")
    for e in errors:
        print(f"error: source: {e}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
