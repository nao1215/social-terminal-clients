#!/usr/bin/env python3
"""Require shared clap groups for limit, output and info in client declarations."""
import re
import sys
from pathlib import Path

from source import closing, rust_code

ROOT = Path(__file__).resolve().parents[2]


def handwritten(text):
    """Yield (line, option) for derive fields declaring a shared long option."""
    code = rust_code(text)
    for match in re.finditer(r'#\[(?:arg|clap)\s*\(', code):
        end = closing(code, match.end(), '(', ')')
        attr = rust_code(text[match.end():end - 1], keep_strings=True)
        long = re.search(r'\blong\b(?:\s*=\s*"([^"]+)")?', attr)
        if not long:
            continue
        field = re.match(r'\s*\]\s*(?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:', code[end:])
        name = long[1] or (field[1] if field else None)
        if name in {'limit', 'output', 'info'}:
            yield text.count('\n', 0, match.start()) + 1, name

    for match in re.finditer(r'\.long\s*\(', code):
        end = closing(code, match.end(), '(', ')')
        value = rust_code(text[match.end():end - 1], keep_strings=True).strip()
        if value in {'"limit"', '"output"', '"info"'}:
            yield text.count('\n', 0, match.start()) + 1, value.strip('"')


def main():
    errors = []
    for path in sorted(ROOT.glob('crates/*-terminal-client/src/**/*.rs')):
        for line, name in handwritten(path.read_text(encoding='utf-8')):
            errors.append(f'{path.relative_to(ROOT)}:{line}: --{name} must use a terminal-kit cli argument group')
    for error in errors:
        print(f'error: shared-cli: {error}', file=sys.stderr)
    return bool(errors)


if __name__ == '__main__':
    sys.exit(main())
