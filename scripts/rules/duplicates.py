#!/usr/bin/env python3
"""Ratchet jscpd clones and duplicated lines at the existing 10/100 threshold.

Reasons, owners, removal conditions and limits live in duplicates.toml.
--update only removes vanished fingerprints; it never approves a new clone.
Failures print every clone location, including existing clones.
"""

import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
JSCPD = "jscpd@5.4.3"
CONFIG = ROOT / ".jscpd.json"
BASELINE = ROOT / "scripts" / "rules" / "jscpd-baseline.json"


def jscpd(*args):
    npx = shutil.which("npx") or shutil.which("npx.cmd")
    if not npx:
        sys.exit("duplicates: npx (Node.js) is needed to run jscpd")
    return subprocess.run([npx, "--yes", JSCPD, "-c", str(CONFIG), *args], cwd=ROOT, capture_output=True, text=True, check=False)


def fingerprints(path):
    return json.loads(path.read_text(encoding="utf-8"))["fingerprints"]


def where(f):
    path = Path(f["name"])
    rel = path.relative_to(ROOT).as_posix() if path.is_absolute() and path.is_relative_to(ROOT) else f["name"]
    return f"{rel}:{f['start']}-{f['end']}"


def check(report, baseline, current, manifest):
    errors = []
    for fingerprint in sorted(current.keys() - baseline.keys()):
        errors.append(f"new clone: {fingerprint}")
    for fingerprint in sorted(baseline.keys() - current.keys()):
        errors.append(f"stale fingerprint: {fingerprint}; remove it")
    for fingerprint in sorted(current.keys() & baseline.keys()):
        if current[fingerprint] > baseline[fingerprint]:
            errors.append(f"{fingerprint}: occurrences grew from {baseline[fingerprint]} to {current[fingerprint]}")
    total = report["statistics"]["total"]
    for key, metric in (("clones", "clones"), ("duplicated_lines", "duplicatedLines")):
        limit = manifest.get("limits", {}).get(key)
        if not isinstance(limit, int) or total[metric] > limit:
            errors.append(f"{key}: {total[metric]} exceeds recorded limit {limit}")
    entries = {}
    for entry in manifest.get("clone", []):
        fingerprint = entry["fingerprint"]
        if fingerprint in entries:
            errors.append(f"duplicate metadata: {fingerprint}")
        entries[fingerprint] = entry
        for field in ("owner", "reason", "remove_when"):
            if not entry.get(field, "").strip():
                errors.append(f"{fingerprint}: missing {field}")
    for fingerprint in baseline.keys() - entries.keys():
        errors.append(f"{fingerprint}: missing owner, reason and removal condition")
    for fingerprint in entries.keys() - baseline.keys():
        errors.append(f"{fingerprint}: stale metadata; remove it")
    return errors


def main():
    with tempfile.TemporaryDirectory() as tmp:
        fresh = Path(tmp) / "baseline.json"
        out = jscpd("--baseline", str(fresh), "--update-baseline", "--absolute",
                    "--reporters", "json", "--output", tmp, "--silent")
        if out.returncode != 0:
            sys.exit(f"duplicates: jscpd failed: {out.stderr.strip()}")
        report = json.loads((Path(tmp) / "jscpd-report.json").read_text(encoding="utf-8"))
        baseline, current = fingerprints(BASELINE), fingerprints(fresh)
        if sys.argv[1:] == ["--update"]:
            # Never re-approve all current copies. Metadata and limits are
            # reviewed separately; leave the baseline untouched on new clones.
            if any(count > baseline.get(fp, 0) for fp, count in current.items()):
                print("error: duplicates: --update refuses new clones", file=sys.stderr)
            else:
                BASELINE.write_text(json.dumps(json.loads(fresh.read_text()), indent=2) + "\n")
                baseline = current
        manifest = tomllib.loads(BASELINE.with_name("duplicates.toml").read_text())
        errors = check(report, baseline, current, manifest)
    if errors:
        for clone in report["duplicates"]:
            print(f"clone: {where(clone['firstFile'])} <-> {where(clone['secondFile'])} ({clone['lines']} lines)", file=sys.stderr)
    for error in errors:
        print(f"error: duplicates: {error}", file=sys.stderr)
    return bool(errors)


if __name__ == "__main__":
    sys.exit(main())
