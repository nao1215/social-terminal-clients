#!/usr/bin/env python3
"""Ratchet physical function lines, including signatures, comments and tests.

No blanket exemption: functions over 200 lines have path/scope/name limits.
Print current counts with --inventory; edit function-length.toml after review.
"""
import json
import re
import sys
import tomllib
from pathlib import Path
from source import rust_code, closing

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = Path(__file__).with_name('function-length.toml')


def functions(text):
    code = rust_code(text)
    result, seen = {}, {}
    bodies = {}
    for fn in re.finditer(r'\bfn\s+(\w+)\b', code):
        # Find a body outside generic arguments, parameters and return types.
        # Const generics may themselves contain braces and function types.
        brackets = []
        for i in range(fn.end(), len(code)):
            c = code[i]
            if c == '{' and not brackets:
                bodies[i] = fn
                break
            if c == ';' and not brackets:
                break  # Trait declaration without a body.
            if c == '>' and code[i - 1] == '-':
                continue
            if c in '(<[{':
                brackets.append(c)
            elif brackets and c in ')>]}':
                if brackets[-1] == dict(zip(')>]}', '(<[{'))[c]:
                    brackets.pop()
    stack, boundary = [], 0
    for token in re.finditer(r'[{};]', code):
        if token[0] == '{':
            header = code[boundary:token.start()]
            fn = bodies.get(token.start())
            scope = re.search(r'\b(?:impl|mod|trait)\b.*', header, re.S)
            label = fn[1] if fn else (' '.join(scope[0].split()) if scope else '')
            if fn:
                key = '::'.join(s for s in [*stack, label] if s)
                seen[key] = seen.get(key, 0) + 1
                if seen[key] > 1:
                    key += f'#{seen[key]}'
                stop = closing(code, token.end(), '{', '}')
                result[key] = text.count('\n', fn.start(), stop) + 1
            stack.append(label)
        elif token[0] == '}' and stack:
            stack.pop()
        boundary = token.end()

    return result


def check(current, recorded):
    errors = []
    for name, lines in current.items():
        if lines > max(200, recorded.get(name, 200)):
            errors.append(f'{name}: {lines} lines exceeds {recorded.get(name, 200)}')
    for name in recorded:
        if current.get(name, 0) <= 200:
            errors.append(f'{name}: stale function limit; remove it')
    return errors


def inventory():
    return {f'{p.relative_to(ROOT).as_posix()}::{name}': lines
            for p in sorted(ROOT.glob('crates/*/src/**/*.rs'))
            for name, lines in functions(p.read_text(encoding='utf-8')).items()}


def main():
    current = inventory()
    if sys.argv[1:] == ['--inventory']:
        print('[functions]')
        for name, lines in current.items():
            if lines > 200:
                print(f'{json.dumps(name)} = {lines}')
        return 0
    recorded = tomllib.loads(MANIFEST.read_text())['functions']
    errors = check(current, recorded)
    for error in errors:
        print(f'error: function-length: {error}', file=sys.stderr)
    return bool(errors)


if __name__ == '__main__':
    sys.exit(main())
