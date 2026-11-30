"""Small lexical Rust helpers for build-free rules, not a type checker."""
import re
from pathlib import Path
from source import rust_code, closing


def product_code(text):
    """Keep offsets; omit comments, literals and cfg(test) items (also inline)."""
    code = rust_code(text)
    for m in reversed(list(re.finditer(r'#\[\s*cfg\s*\(\s*test\s*\)\s*\]', code))):
        tail = code[m.end():]
        end = re.search(r'[;{]', tail)
        if end:
            start = m.end() + end.start()
            stop = closing(code, start + 1, '{', '}') if code[start] == '{' else start + 1
            code = code[:m.start()] + re.sub(r'[^\n]', ' ', code[m.start():stop]) + code[stop:]
    return code


def sources(root):
    return {p.relative_to(root).as_posix(): p.read_text(encoding='utf-8')
            for p in sorted(root.glob('crates/*/src/**/*.rs'))
            if not any(part in {'tests', 'test_support', 'testdata'} for part in p.parts)
            and p.stem != 'tests' and not p.stem.endswith('_tests')}


def imports(code):
    """Expand nested use trees and aliases into (local name, path) pairs."""
    def expand(tree, prefix=''):
        depth, start, pieces = 0, 0, []
        for i, c in enumerate(tree):
            depth += (c == '{') - (c == '}')
            if c == ',' and depth == 0:
                pieces.append(tree[start:i])
                start = i + 1
        pieces.append(tree[start:])
        for piece in pieces:
            piece = piece.strip()
            if not piece:
                continue
            if '{' in piece:
                head, rest = piece.split('{', 1)
                yield from expand(rest.rsplit('}', 1)[0], prefix + head.strip())
            else:
                parts = re.split(r'\s+as\s+', piece)
                path = prefix + parts[0].strip()
                if path.endswith('::self'):
                    path = path[:-6]
                yield (parts[-1].strip() if len(parts) > 1 else path.split('::')[-1], path)
    for match in re.finditer(r'\buse\s+([^;]+);', code):
        yield from expand(match[1])


def without_imports(code):
    return re.sub(r'\buse\s+[^;]+;', '', code)


def module_path(path):
    parts = list(Path(path).parts)
    parts = parts[parts.index('src') + 1:]
    parts[-1] = Path(parts[-1]).stem
    if parts[-1] in {'main', 'lib', 'mod'}:
        parts.pop()
    return '::'.join(['crate', *parts])


def absolute(target, module):
    if target == 'super':
        return module.rpartition('::')[0]
    if target == 'self':
        return module
    while target.startswith('super::'):
        module = module.rpartition('::')[0]
        target = target[7:]
    if target.startswith('self::'):
        target = target[6:]
    if target.startswith(('crate::', 'terminal_kit::')):
        return target
    return module + '::' + target


