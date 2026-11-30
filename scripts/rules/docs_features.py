#!/usr/bin/env python3
"""Check feature coverage in the website's named sections.

features.toml maps each feature to its primary page and heading. A page's
front-matter title acts as its top-level heading, but metadata and HTML
comments never count as coverage. Client binary names in prose, tables and
examples count; names in other sections or link destinations do not. This
checks coverage, not the meaning of prose or individual key bindings.

Use cli.py's help walker when a binary exists, otherwise its committed
surface file. --committed forces the build-free path for fast.sh;
--require-built makes CI fail rather than silently use an old surface.
Environment support is declared with source evidence because --help does
not list every variable; full-screen support comes from clients.toml.
"""

import argparse
import os
import re
import sys
import tomllib
from pathlib import Path

import cli

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = Path(__file__).with_name("features.toml")


def load_surfaces(root, clients, bin_dir, committed=False, require_built=False):
    surfaces = {}
    for name, conf in clients.items():
        binary = bin_dir / (name + (".exe" if os.name == "nt" else ""))
        if not committed and binary.is_file():
            tree = cli.walk(str(binary), conf["crate"])
            # Preserve path-local flags, including names also present at root.
            items = {" ".join(path) for path in tree if path}
            items.update(" ".join((*path, flag)) for path, (_, flags, _, _) in tree.items() for flag in flags)
        else:
            if require_built:
                raise ValueError(f"{binary} is not built; run cargo build --workspace --bins")
            items = cli.read_items((root / "doc/cli-surface" / f"{name}.txt").read_text(encoding="utf-8"))
            # Drop the short name and the <VALUE> arity marker cli.py records.
            items = {re.sub(r"( \(-\w\))?( <VALUE>)?$", "", item) for item in items if "[" not in item}
        surfaces[name] = items
    return surfaces


def implementing(feature, surfaces, clients):
    if "clients" in feature:
        names = set(feature["clients"])
        if not feature.get("evidence") or names - clients.keys():
            raise ValueError("explicit clients need source evidence and known client names")
        return names
    if feature.get("tui"):
        return {name for name, conf in clients.items() if conf.get("tui")}
    command, flag = feature.get("command"), feature.get("flag")
    if not command and not flag:
        raise ValueError("feature needs a command, flag, tui or explicit clients with evidence")
    if command:
        item = f"{command} {flag}" if flag else command
        return {name for name, items in surfaces.items() if item in items}
    return {name for name, items in surfaces.items() if any(item.split()[-1] == flag for item in items)}


def section(text, heading):
    """Return one heading's body including subsections, or reject missing/ambiguous headings."""
    text = re.sub(r"<!--.*?-->", "", text, flags=re.S)
    lines = text.splitlines()
    title = None
    if lines and lines[0] == "---":
        end = lines.index("---", 1)
        title = next((line[6:].strip().strip('\"\'') for line in lines[1:end] if line.startswith("title:")), None)
        lines = lines[end + 1:]
    headings = []
    fence = None
    for index, line in enumerate(lines):
        marker = re.match(r"^\s{0,3}(`{3,}|~{3,})", line)
        if marker:
            value = marker.group(1)
            if fence is None:
                fence = value
            elif value[0] == fence[0] and len(value) >= len(fence):
                fence = None
            continue
        if fence is None:
            match = re.match(r"^(#{1,6})\s+(.+?)\s*#*\s*$", line)
            if match:
                headings.append((index, len(match[1]), match[2]))
    if title == heading:
        return "\n".join(lines)
    matches = [(index, level) for index, level, name in headings if name == heading]
    if len(matches) != 1:
        raise ValueError(f"heading {heading!r} must occur exactly once (found {len(matches)})")
    start, level = matches[0]
    end = next((index for index, depth, _ in headings if index > start and depth <= level), len(lines))
    return "\n".join(lines[start + 1:end])


def check(root, features, surfaces, clients):
    errors = []
    pattern = re.compile(r"(?<![\w-])(?:" + "|".join(re.escape(name) for name in clients) + r")(?![\w-])")
    for name, feature in features.items():
        where = f"{feature['page']} / {feature['heading']} ({name})"
        try:
            expected = implementing(feature, surfaces, clients)
            body = section((root / feature["page"]).read_text(encoding="utf-8"), feature["heading"])
            # A link to another client's page is not a description of support.
            body = re.sub(r"\]\([^\n)]*\)", "]", body)
            actual = set(pattern.findall(body))
            missing, extra = expected - actual, actual - expected
            if missing:
                errors.append(f"{where}: missing clients: {', '.join(sorted(missing))}")
            if extra:
                errors.append(f"{where}: clients without this feature: {', '.join(sorted(extra))}")
        except (OSError, ValueError) as error:
            errors.append(f"{where}: {error}")
    return errors


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path, default=Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")) / "debug")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--committed", action="store_true")
    mode.add_argument("--require-built", action="store_true")
    args = parser.parse_args()
    try:
        clients = tomllib.loads(cli.CLIENTS.read_text(encoding="utf-8"))
        features = tomllib.loads(MANIFEST.read_text(encoding="utf-8"))["features"]
        surfaces = load_surfaces(ROOT, clients, args.bin_dir.resolve(), args.committed, args.require_built)
        errors = check(ROOT, features, surfaces, clients)
    except (OSError, ValueError) as error:
        errors = [str(error)]
    for error in errors:
        print(f"error: docs-features: {error}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
