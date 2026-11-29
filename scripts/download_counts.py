#!/usr/bin/env python3
"""Count release archive downloads once, including repositories before migration.

Uses read-only gh api calls. Authentication comes from GH_TOKEN (GITHUB_TOKEN in
CI); the Python code uses only the standard library. Only archive downloads count,
not checksum files, signatures, SBOMs, licenses or GitHub source archives.
"""
import argparse
from decimal import Decimal, ROUND_HALF_UP
import json
from pathlib import Path
import subprocess
import sys

CLIENTS = ("bsky", "msky", "mstdn", "nstr")
HISTORICAL = {
    "nao1215/bluesky-terminal-client": {"bsky"},
    "nao1215/misskey-terminal-client": {"msky"},
}


def api(path, *, paginate=False, missing_ok=False):
    command = ["gh", "api", path]
    if paginate:
        command += ["--paginate", "--slurp"]
    result = subprocess.run(command, text=True, capture_output=True, check=False)
    if result.returncode:
        try:
            status = str(json.loads(result.stdout).get("status"))
        except (ValueError, AttributeError):
            status = ""
        if missing_ok and status == "404":
            return None
        raise RuntimeError(f"gh api {path}: {result.stderr.strip()}")
    data = json.loads(result.stdout)
    return [item for page in data for item in page] if paginate else data


def format_count(count):
    """Round half up to one decimal, promoting 999.95k to 1m."""
    if not isinstance(count, int) or isinstance(count, bool) or count < 0:
        raise ValueError("download count must be a nonnegative integer")
    units = ((1, ""), (10**3, "k"), (10**6, "m"), (10**9, "b"), (10**12, "t"))
    for index, (scale, suffix) in enumerate(units):
        value = (Decimal(count) / scale).quantize(Decimal("0.1"), rounding=ROUND_HALF_UP)
        if value < 1000 or index == len(units) - 1:
            return format(value, "f").removesuffix(".0") + suffix
    raise AssertionError("unreachable")


def count_assets(assets, clients=CLIENTS):
    """Filter archives by client prefix; asset IDs deduplicate repeated pages."""
    totals = dict.fromkeys(CLIENTS, 0)
    seen = set()
    for asset in assets:
        if asset["id"] in seen:
            continue
        seen.add(asset["id"])
        name = asset["name"]
        if not name.endswith((".tar.gz", ".zip")):
            continue
        for client in clients:
            if name.startswith(client + "-"):
                count = asset["download_count"]
                if not isinstance(count, int) or isinstance(count, bool) or count < 0:
                    raise ValueError(f"invalid download_count for {name}")
                totals[client] += count
                break
    return totals


def collect(repository, request=api):
    # Old repository names can redirect to this repository after a rename.
    # Merge their allowed clients by immutable repository ID before counting.
    sources = {}
    missing = []
    for name, clients in [(repository, set(CLIENTS)), *HISTORICAL.items()]:
        metadata = request(f"repos/{name}", missing_ok=name != repository)
        if metadata is None:
            missing.append(name)
            continue
        source = sources.setdefault(metadata["id"], {"repository": metadata["full_name"], "clients": set(), "aliases": []})
        source["clients"].update(clients)
        source["aliases"].append(name)
    totals = dict.fromkeys(CLIENTS, 0)
    details = []
    for source in sources.values():
        name = source["repository"]
        releases = request(f"repos/{name}/releases?per_page=100", paginate=True)
        assets = []
        seen = set()
        for release in releases:
            if release["draft"] or release["id"] in seen:
                continue
            seen.add(release["id"])
            assets.extend(request(f"repos/{name}/releases/{release['id']}/assets?per_page=100", paginate=True))
        counts = count_assets(assets, source["clients"])
        for client, count in counts.items():
            totals[client] += count
        details.append({"repository": name, "aliases": source["aliases"], "counts": counts})
    return {"counts": totals, "sources": details, "missing": missing}


def write_badges(directory, counts):
    directory.mkdir(parents=True, exist_ok=True)
    for client in CLIENTS:
        badge = {"schemaVersion": 1, "label": "downloads", "message": format_count(counts[client])}
        (directory / f"{client}.json").write_text(json.dumps(badge, sort_keys=True) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repository", default="nao1215/social-terminal-clients")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    try:
        report = collect(args.repository)
        write_badges(args.output, report["counts"])
    except (RuntimeError, ValueError, OSError, KeyError) as error:
        print(f"error: {error}", file=sys.stderr)
        return 1
    print(json.dumps(report, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())
