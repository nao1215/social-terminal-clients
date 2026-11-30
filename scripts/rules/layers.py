#!/usr/bin/env python3
"""Guard three dependency directions with exact, reasoned exceptions.

Lexical check: understands use trees, aliases and qualified references, not
Rust type inference or macros. Types and worker messages remain permitted.
"""
import re
import sys
import tomllib
from pathlib import Path
from rust_scan import product_code, sources, imports, without_imports, module_path, absolute

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = Path(__file__).with_name('layers.toml')


def violations(files):
    found = []
    for path, text in files.items():
        code = product_code(text)
        module = module_path(path)
        refs = [(alias, absolute(target, module) if target.startswith(("super::", "self::")) else target)
                for alias, target in imports(code)]
        code = without_imports(code)
        # Resolve imported aliases for qualified calls as well as direct paths.
        for alias, target in refs:
            if alias != '*':
                code = re.sub(r'(?<![\w:])' + re.escape(alias) + r'(?=\s*::)', lambda _: target, code)
        rules = []
        parts = Path(path).parts
        if 'cli' in parts or Path(path).stem in {'cli', 'commands'}:
            rules.append(('cli-tui', r'\bcrate\s*::\s*tui\b'))
            if any(re.match(r'crate::tui(?:$|::)', target) for _, target in refs):
                found.append({'path': path, 'rule': 'cli-tui', 'reference': 'crate::tui'})
        if 'api' in parts or Path(path).stem == 'api':
            rules.append(('api-cli', r'\bcrate\s*::\s*cli\b'))
            if any(re.match(r'crate::cli(?:$|::)', target) for _, target in refs):
                found.append({'path': path, 'rule': 'api-cli', 'reference': 'crate::cli'})
        if 'tui' in parts and (any(p in {'app', 'view'} or p.startswith(('app.', 'view.')) for p in parts)
                               or re.search(r'\bimpl\s+App\b', code)):
            rules.append(('ui-transport', r'\b(?:[\w]+\s*::\s*)*(?:Client|Agent|ClientBuilder|AgentBuilder)\s*::\s*(?:new\w*|builder|config_builder|default|connect)\s*\('))
            rules.append(('ui-transport', r'\b(?:tungstenite|new_posts|reqwest)\s*::\s*(?:connect|websocket|sse|Client::new)\s*\('))
        for rule, pattern in rules:
            for m in re.finditer(pattern, code):
                reference = re.sub(r'\s+', '', m[0]).rstrip('(')
                found.append({'path': path, 'rule': rule, 'reference': reference})
    # Counts prevent an exception silently permitting a second occurrence.
    grouped = {}
    for item in found:
        key = tuple(item.values())
        grouped[key] = grouped.get(key, 0) + 1
    return [dict(zip(('path', 'rule', 'reference'), key), count=count)
            for key, count in sorted(grouped.items())]


def check(files, exceptions):
    actual = { (v['path'], v['rule'], v['reference']): v['count'] for v in violations(files) }
    errors, recorded = [], {}
    for entry in exceptions:
        key = (entry['path'], entry['rule'], entry['reference'])
        if key in recorded or not entry.get('reason', '').strip():
            errors.append(f'{key}: duplicate exception or missing reason')
        recorded[key] = entry.get('count', 1)
        if key not in actual:
            errors.append(f'{key}: stale exception; remove it')
    for key, count in actual.items():
        if count > recorded.get(key, 0):
            errors.append(f'{key}: forbidden dependency ({count} occurrences)')
    return errors


def main():
    errors = check(sources(ROOT), tomllib.loads(MANIFEST.read_text()).get('exception', []))
    for error in errors:
        print(f'error: layers: {error}', file=sys.stderr)
    return bool(errors)


if __name__ == '__main__':
    sys.exit(main())
