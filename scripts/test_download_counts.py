"""Download badges: archive selection, redirects, pagination and rounding."""
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

import download_counts as counts


def asset(id, name, downloads):
    return {"id": id, "name": name, "download_count": downloads}


class Counting(unittest.TestCase):
    def test_archives_only_and_duplicate_ids(self):
        assets = [asset(1, "bsky-v0.15.0-linux.tar.gz", 12), asset(2, "msky-v0.1.1-windows.zip", 8),
                  asset(3, "mstdn-v0.1.0-macos.tar.gz", 3), asset(4, "nstr-v0.1.0-linux.tar.gz", 7),
                  asset(5, "bsky-v0.15.0.cdx.json", 100), asset(6, "bsky-v0.15.0-THIRD_PARTY_LICENSES.html", 100),
                  asset(7, "bsky-v0.15.0.intoto.jsonl", 100), asset(8, "checksums.txt", 100),
                  asset(9, "checksums.txt.sigstore.json", 100), asset(10, "other.tar.gz", 100),
                  asset(11, "bskyish.zip", 100), asset(12, "bsky-v1.zip.sig", 100)]
        self.assertEqual(counts.count_assets(assets + assets), {"bsky": 12, "msky": 8, "mstdn": 3, "nstr": 7})
        self.assertEqual(counts.count_assets(assets, {"msky"}), {"bsky": 0, "msky": 8, "mstdn": 0, "nstr": 0})
        self.assertEqual(counts.count_assets([]), dict.fromkeys(counts.CLIENTS, 0))

    def test_repository_redirects_are_counted_once_and_history_is_filtered(self):
        calls = []
        def request(path, **kwargs):
            calls.append(path)
            if path in ("repos/o/current", "repos/nao1215/bluesky-terminal-client"):
                return {"id": 1, "full_name": "o/current"}
            if path == "repos/nao1215/misskey-terminal-client":
                return {"id": 2, "full_name": "o/old-msky"}
            if "/assets?" in path:
                self.assertTrue(kwargs["paginate"])
                return [asset(1, "bsky-v1.0.0-linux.tar.gz", 10), asset(2, "msky-v1.0.0-win.zip", 20)]
            self.assertTrue(kwargs["paginate"])
            # Prereleases count too; drafts and duplicate release IDs do not.
            return [{"id": 7, "draft": False, "prerelease": True}, {"id": 7, "draft": False}, {"id": 8, "draft": True}]
        report = counts.collect("o/current", request)
        self.assertEqual(report["counts"], {"bsky": 10, "msky": 40, "mstdn": 0, "nstr": 0})
        self.assertEqual(len([p for p in calls if "/assets?" in p]), 2)
        self.assertEqual(len(report["sources"]), 2)

    def test_missing_history_and_empty_releases(self):
        def request(path, **kwargs):
            if path == "repos/o/current":
                return {"id": 1, "full_name": "o/current"}
            if "releases?" in path:
                return []
            self.assertTrue(kwargs["missing_ok"])
            return None
        result = counts.collect("o/current", request)
        self.assertEqual(result["counts"], dict.fromkeys(counts.CLIENTS, 0))
        self.assertEqual(set(result["missing"]), set(counts.HISTORICAL))

    def test_api_pagination_and_fail_closed(self):
        with patch.object(counts.subprocess, "run", return_value=subprocess.CompletedProcess([], 0, '[[1,2],[3]]', '')) as run:
            self.assertEqual(counts.api("releases", paginate=True), [1, 2, 3])
            self.assertIn("--paginate", run.call_args.args[0])
            self.assertIn("--slurp", run.call_args.args[0])
        for status in [403, 404, 429, 500]:
            with patch.object(counts.subprocess, "run", return_value=subprocess.CompletedProcess([], 1, json.dumps({"status": str(status)}), 'failed')):
                if status == 404:
                    self.assertIsNone(counts.api("old", missing_ok=True))
                else:
                    with self.assertRaises(RuntimeError):
                        counts.api("old", missing_ok=True)
                with self.assertRaises(RuntimeError):
                    counts.api("current")

    def test_badge_schema_and_only_four_files(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp)
            counts.write_badges(directory, {"bsky": 1200, "msky": 99, "mstdn": 0, "nstr": 1})
            self.assertEqual(sorted(p.name for p in directory.iterdir()), ["bsky.json", "msky.json", "mstdn.json", "nstr.json"])
            self.assertEqual(json.loads((directory / "bsky.json").read_text(encoding="utf-8")), {"schemaVersion": 1, "label": "downloads", "message": "1.2k"})

    def test_rounding_boundaries(self):
        for value, expected in [(0, "0"), (1, "1"), (999, "999"), (1000, "1k"), (1049, "1k"), (1050, "1.1k"),
                                (1200, "1.2k"), (999949, "999.9k"), (999950, "1m"), (1000000, "1m"),
                                (1250000, "1.3m"), (999950000, "1b"), (10**12, "1t")]:
            with self.subTest(value=value):
                self.assertEqual(counts.format_count(value), expected)
        for invalid in [-1, True, 1.5]:
            with self.assertRaises(ValueError):
                counts.format_count(invalid)
            with self.assertRaises(ValueError):
                counts.count_assets([asset(1, "bsky-v1.zip", invalid)])


if __name__ == "__main__":
    unittest.main()
