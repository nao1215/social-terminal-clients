#!/usr/bin/env python3
"""Find orphan fixtures by resolved path, never by basename across crates.

Scan executable source and atago specs, excluding comments, documentation and
fuzz corpora and generated Python bytecode. Literal paths are relative to the consumer or its crate; Rust
include macros are relative only to the source file. Python imports resolve
beside their testdata module. Literal read_dir/glob directories keep children.
Dynamic paths and fixture provenance documents need an exact manifest entry
with a consumer and reason in fixtures.toml. Stale entries fail too.
"""
import ast
import io
import tokenize
import re
import sys
import tomllib
from pathlib import Path

from source import rust_code

ROOT = Path(__file__).resolve().parents[2]
LITERAL = re.compile(r'''["']([^"'\n]+)["']''')
PATH = re.compile(r'(?:\$\{specdir\}/)?(?:[\w.-]+/)+[\w.*?/-]+')
INCLUDE = re.compile(r'include_(?:bytes|str)!\s*\(\s*(?:r(?P<hashes>#{0,255}))?"(?P<path>[^"]+)"(?(hashes)(?P=hashes))\s*\)')


def check(root, manifest=""):
    root = root.resolve()
    candidates = {p.resolve() for p in (root / "crates").rglob("*")
                  if p.is_file() and "testdata" in p.relative_to(root).parts
                  and "fuzz" not in p.relative_to(root).parts
                  and "__pycache__" not in p.parts}
    used = set()
    errors = []
    consumers = (p for directory in ("crates", "scripts", ".github")
                 for p in (root / directory).rglob("*"))
    for src in consumers:
        parts = src.relative_to(root).parts
        crate = root / "crates" / parts[1] if parts[0] == "crates" else root
        if not src.is_file() or src.suffix not in {".rs", ".py", ".sh", ".yaml"}:
            continue
        if "fuzz" in src.relative_to(root).parts:
            continue
        text = src.read_text(encoding="utf-8")
        if src.suffix == ".rs":
            text = rust_code(text, keep_strings=True)
            for match in INCLUDE.finditer(text):
                used.add((src.parent / match["path"]).resolve())
            # Do not reinterpret include paths against the crate root.
            text = INCLUDE.sub("", text)
        elif src.suffix == ".py":
            # Python's tokenizer knows that a # in a string is not a comment.
            tokens = tokenize.generate_tokens(io.StringIO(text).readline)
            text = tokenize.untokenize(t for t in tokens if t.type != tokenize.COMMENT)
        else:
            # Shell and YAML comment starts outside quoted strings.
            text = re.sub(r"""("(?:[^"\\]|\\.)*"|'[^']*')|(?<!\S)#[^\n]*""",
                          lambda m: m[1] or "", text)
        values = [m[1] for m in LITERAL.finditer(text)]
        if src.suffix in {".yaml", ".sh"}:
            values.extend(m[0] for m in PATH.finditer(text))
        for value in values:
            value = value.removeprefix("${specdir}/")
            if "/" not in value:
                continue
            for base in (src.parent, crate, root):
                path = (base / value.lstrip("/")).resolve()
                if path in candidates and path != src.resolve():
                    used.add(path)
        # Helpers commonly join a literal directory with literal case names.
        # Resolve those pairs within this consumer, never across crates.
        for directory in values:
            if "/" not in directory:
                continue
            for base in (src.parent, crate):
                folder = (base / directory).resolve()
                if not folder.is_dir():
                    continue
                for name in values:
                    if "/" not in name:
                        used.add((folder / name).resolve())
        # Only an explicit walk grants reachability to a whole directory.
        for match in re.finditer(r'(?:read_dir|glob|rglob)\s*\(\s*["\']([^"\']+)["\']', text):
            for base in (src.parent, crate):
                directory = (base / match[1]).resolve()
                used.update(p for p in candidates if directory in p.parents)
        for match in re.finditer(r"""Path\(["']([^"']+)["']\)\.(r?glob)\(["']([^"']+)["']\)""", text):
            for base in (src.parent, crate):
                directory = base / match[1]
                if directory.is_dir():
                    matches = getattr(directory, match[2])(match[3])
                    used.update(p.resolve() for p in matches if p.is_file())
        if src.suffix == ".py" and "testdata" in src.parts:
            for node in ast.walk(ast.parse(text)):
                modules = []
                if isinstance(node, ast.Import):
                    modules = [alias.name for alias in node.names]
                elif isinstance(node, ast.ImportFrom):
                    modules = [node.module or ""]
                    if node.module is None:
                        modules = [alias.name for alias in node.names]
                for module in modules:
                    used.add((src.parent / (module.replace(".", "/") + ".py")).resolve())
    entries = tomllib.loads(manifest).get("exception", [])
    seen = set()
    for entry in entries:
        name = entry.get("path", "")
        path = (root / name).resolve()
        consumer = (root / entry.get("consumer", "")).resolve()
        if path in seen or path not in candidates or not consumer.is_file() or not entry.get("reason", "").strip():
            errors.append(f"{name}: exception needs a unique existing fixture, consumer and reason")
        elif path in used:
            errors.append(f"{name}: exception is obsolete; a literal consumer exists")
        else:
            used.add(path)
        seen.add(path)
    errors.extend(f"{p.relative_to(root).as_posix()}: no consumer" for p in sorted(candidates - used))
    return errors


def main():
    manifest = ROOT / "scripts/rules/fixtures.toml"
    errors = check(ROOT, manifest.read_text() if manifest.exists() else "")
    for error in errors:
        print(f"error: fixtures: {error}", file=sys.stderr)
    return bool(errors)


if __name__ == "__main__":
    sys.exit(main())
