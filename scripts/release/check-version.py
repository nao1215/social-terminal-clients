#!/usr/bin/env python3
"""Require a single release version across the tag, packages, lock and notes."""
import argparse
from datetime import date
from pathlib import Path
import re
import sys
import tomllib

CLIENTS = {
    "bsky": "bluesky-terminal-client",
    "msky": "misskey-terminal-client",
    "mstdn": "mastodon-terminal-client",
    "nstr": "nostr-terminal-client",
    "Shared library": "terminal-kit",
}
VERSION = r"(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?(?:\+[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?"


def notes(path, version):
    text = path.read_text(encoding="utf-8")
    headings = list(re.finditer(r"^## \[([^\]]+)\](.*)$", text, re.M))
    released = [h for h in headings if h[1] != "Unreleased"]
    if not released or released[0][1] != version:
        raise ValueError(f"{path}: latest release must be {version}")
    matches = [h for h in headings if h[1] == version]
    if len(matches) != 1:
        raise ValueError(f"{path}: expected one section for {version}")
    heading = matches[0]
    suffix = re.fullmatch(r" - (\d{4}-\d{2}-\d{2})", heading[2])
    if not suffix:
        raise ValueError(f"{path}: release heading needs an ISO date")
    day = date.fromisoformat(suffix[1])
    end = next((h.start() for h in headings if h.start() > heading.start()), len(text))
    body = text[heading.end():end].strip()
    if not body or not re.search(r"^(?:- .+|No changes\.?|[^#\s|].+)$", body, re.M):
        raise ValueError(f"{path}: release needs notes or No changes")
    return day, body


def check(root, tag, toolchain):
    if not re.fullmatch("v" + VERSION, tag):
        raise ValueError(f"tag {tag} must be v<version>")
    version = tag[1:]
    if not re.fullmatch(r"\d+\.\d+(?:\.\d+)?", toolchain):
        raise ValueError("release toolchain must be an explicit version")
    def rust_tuple(value):
        return tuple(int(n) for n in (value.split(".") + ["0"] * 3)[:3])
    day, body = notes(root / "CHANGELOG.md", version)
    lock = tomllib.loads((root / "Cargo.lock").read_text(encoding="utf-8"))
    for client, crate in CLIENTS.items():
        folder = root / "crates" / crate
        manifest = tomllib.loads((folder / "Cargo.toml").read_text(encoding="utf-8"))
        package = manifest["package"]
        if package["name"] != crate or package["version"] != version:
            raise ValueError(f"{crate}: Cargo.toml must name {crate} {version}")
        if rust_tuple(toolchain) < rust_tuple(package["rust-version"]):
            raise ValueError(f"{crate}: release compiler is older than rust-version")
        locked = [p for p in lock["package"] if p["name"] == crate and "source" not in p]
        if len(locked) != 1 or locked[0]["version"] != version:
            raise ValueError(f"{crate}: Cargo.lock version must be {version}")
        if crate != "terminal-kit":
            tables = [manifest, *manifest.get("target", {}).values()]
            found = False
            for table in tables:
                for key in ("dependencies", "dev-dependencies", "build-dependencies"):
                    dep = table.get(key, {}).get("terminal-kit")
                    if dep is not None:
                        found = True
                        if not isinstance(dep, dict) or dep.get("version") != version or dep.get("path") != "../terminal-kit":
                            raise ValueError(f"{crate}: {key} needs terminal-kit path and version {version}")
            if not found:
                raise ValueError(f"{crate}: terminal-kit dependency missing")
        crate_day, crate_body = notes(folder / "CHANGELOG.md", version)
        if crate_day != day:
            raise ValueError(f"{crate}: changelog date differs from root")
        # Strip cell whitespace before comparing, and refuse duplicate rows.
        rows = [[cell.strip().strip("`") for cell in line.split("|")[1:-1]]
                for line in body.splitlines() if line.startswith("|")]
        rows = [row for row in rows if len(row) > 1 and row[1] == crate]
        if rows != [[client, crate, version]]:
            raise ValueError(f"{crate}: root version table must list {client}, {crate}, {version} once")
        title = client if crate != "terminal-kit" else crate
        sections = re.findall(r"^### " + re.escape(title) + r"\n(.*?)(?=^### |\Z)", body, re.M | re.S)
        if len(sections) != 1 or not re.search(r"^(?:- .+|No changes\.?)$", sections[0], re.M):
            raise ValueError(f"{crate}: root summary needs a list or No changes")
        if f"crates/{crate}/CHANGELOG.md" not in sections[0]:
            raise ValueError(f"{crate}: root summary needs a changelog link")
        if (crate_body.rstrip(".") == "No changes") != bool(re.search(r"^No changes\.?$", sections[0], re.M)):
            raise ValueError(f"{crate}: No changes disagrees with crate changelog")
    return version


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("tag")
    parser.add_argument("toolchain")
    parser.add_argument("root", nargs="?", type=Path, default=Path(__file__).resolve().parents[2])
    args = parser.parse_args()
    try:
        version = check(args.root, args.tag, args.toolchain)
    except (ValueError, OSError, KeyError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(f"ok: all five crates, Cargo.lock and changelogs agree on {version}; compiler {args.toolchain}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
