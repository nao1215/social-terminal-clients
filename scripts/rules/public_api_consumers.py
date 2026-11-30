#!/usr/bin/env python3
"""Require product references or exact reasons for terminal-kit's public API.

Uses the committed cargo-public-api inventory (including fields and methods).
Resolves lexical import aliases/re-exports; method and field references require
both the owner type and member spelling in product code. This is an audit aid,
not Rust type inference. Tests, strings, comments and unused imports do not count.
Trait implementations and test-support API need explicit reasons too.
"""
import re
import sys
import tomllib
from pathlib import Path
from rust_scan import product_code, sources, imports, without_imports, module_path, absolute

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = Path(__file__).with_name('public-api-consumers.toml')


def items(api):
    result = {}
    for line in api.splitlines():
        if not line.startswith('pub '):
            continue
        # Remove generic arguments, which can themselves mention library types.
        clean = re.sub(r'<[^<>]*>', '', line)
        match = re.search(r'\bterminal_kit(?:::\w+)*', clean)
        if match:
            result[match[0]] = line
    return result


def references(files):
    files = {path: product_code(text) for path, text in files.items()
             if '/terminal-kit/' not in path and not any(p in {'tests', 'test_support'} for p in Path(path).parts)
             and not Path(path).stem.endswith('_tests') and Path(path).stem != 'tests'}
    bindings = {}
    for path, code in files.items():
        crate = path.split('/src/')[0]
        module = module_path(path)
        for local, target in imports(code):
            bindings[(crate, module + '::' + local)] = absolute(target, module)

    def resolve(crate, target):
        seen = set()
        while target not in seen:
            seen.add(target)
            prefix = target
            while prefix:
                if (crate, prefix) in bindings:
                    target = bindings[(crate, prefix)] + target[len(prefix):]
                    break
                prefix = prefix.rpartition('::')[0]
            else:
                break
        return target

    result = []
    for path, code in files.items():
        crate, module = path.split('/src/')[0], module_path(path)
        body = without_imports(code)
        aliases = {local: resolve(crate, absolute(target, module))
                   for local, target in imports(code) if local != '*'}
        # Parent glob imports are common in split inherent impls.
        for local, target in imports(code):
            if local == '*':
                prefix = absolute(target[:-3], module) + '::'
                for (other, name), value in bindings.items():
                    if other == crate and name.startswith(prefix) and '::' not in name[len(prefix):]:
                        aliases.setdefault(name[len(prefix):], resolve(crate, value))
        paths = set()
        for match in re.finditer(r'(?<![\w:])(?:[A-Za-z_]\w*)(?:::[A-Za-z_]\w*)*', body):
            head, _, suffix = match[0].partition('::')
            target = aliases.get(head, head) + ('::' + suffix if suffix else '')
            if target.startswith(('crate::', 'self::', 'super::')):
                target = resolve(crate, absolute(target, module))
            if target.startswith('terminal_kit::'):
                paths.add(target)
        result.append((paths, body))
    return result


def missing(api, files):
    refs = references(files)
    unused = {}
    for item, declaration in items(api).items():
        if item == 'terminal_kit':
            continue
        used = False
        for paths, body in refs:
            if any(p == item or p.startswith(item + '::') for p in paths):
                used = True
                break
            owner, _, member = item.rpartition('::')
            # Inherent methods and fields are used through values, not type paths.
            if owner.split('::')[-1][:1].isupper() and any(p == owner or p.startswith(owner + '::') for p in paths):
                if (re.search(r'\.\s*' + re.escape(member) + r'\b', body)
                        or (declaration.startswith('pub terminal_kit::')
                            and re.search(r'\b' + re.escape(member) + r'\s*:(?!:)', body))):
                    used = True
                    break
        if not used:
            unused[item] = declaration
    return unused


def check(api, files, exceptions):
    unused = missing(api, files)
    errors, seen = [], set()
    entries = [dict(item=item, reason=entry.get('reason', '')) for entry in exceptions
               for item in entry.get('items', [entry.get('item')])]
    for entry in entries:
        item = entry['item']
        if item in seen or not entry.get('reason', '').strip():
            errors.append(f'{item}: duplicate exception or missing reason')
        seen.add(item)
        if item not in unused:
            errors.append(f'{item}: stale exception; remove it')
    errors.extend(f'{item}: no client product consumer or reason' for item in unused.keys() - seen)
    return sorted(errors)


def main():
    api = (ROOT / 'crates/terminal-kit/public-api.txt').read_text()
    errors = check(api, sources(ROOT), tomllib.loads(MANIFEST.read_text()).get('exception', []))
    for error in errors:
        print(f'error: public-api-consumers: {error}', file=sys.stderr)
    return bool(errors)


if __name__ == '__main__':
    sys.exit(main())
