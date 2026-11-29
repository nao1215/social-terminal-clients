#!/usr/bin/env python3
"""Check PR selection and failed/partial report handling without starting servers."""
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch

import ci

import matrix
import results


class Selection(unittest.TestCase):
    def test_nightly_and_manual_have_independent_heavy_jobs(self):
        for event in ("schedule", "workflow_dispatch"):
            jobs = matrix.select(event)
            self.assertEqual(len(jobs), 18)
            self.assertEqual(len({(j["client"], j["server"], j["group"]) for j in jobs}), 18)
            self.assertEqual({j["group"] for j in jobs}, {"core", "heavy"})
            for client, server in (("mstdn", "akkoma"), ("mstdn", "pleroma"), ("bsky", "pds")):
                self.assertEqual({j["group"] for j in jobs if (j["client"], j["server"]) == (client, server)}, {"core", "heavy"})

    def test_pr_paths_select_only_affected_fast_servers(self):
        cases = [(["crates/mastodon-terminal-client/src/main.rs"], {"gotosocial"}),
                 (["crates/nostr-terminal-client/e2e/compat/relays.atago.yaml"], {"strfry", "nostr-rs-relay"}),
                 (["crates/misskey-terminal-client/src/main.rs"], set()),
                 (["README.md"], set()),
                 (["crates/bluesky-terminal-client/src/main.rs"], {"pds"}),
                 (["Cargo.lock"], {"pds", "gotosocial", "strfry", "nostr-rs-relay"}),
                 (["crates/terminal-kit/src/lib.rs"], {"pds", "gotosocial", "strfry", "nostr-rs-relay"}),
                 (["scripts/compat/ci.py"], {"pds", "gotosocial", "strfry", "nostr-rs-relay"})]
        for paths, expected in cases:
            with self.subTest(paths=paths):
                jobs = matrix.select("pull_request", paths)
                self.assertEqual({j["server"] for j in jobs}, expected)
                self.assertTrue(all(j["group"] == "usable" for j in jobs))


class Retry(unittest.TestCase):
    def test_pds_dispatch_retains_version_and_clears_stale_reports(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            output = root / "target/compat/bsky-pds-heavy"
            output.mkdir(parents=True)
            (output / "pds.json").write_text('{"suites": []}')
            (output / "pds-server.json").write_text('{"version": "stale"}')

            def run(command, cwd, env):
                self.assertEqual(command, [str(root / "scripts/compat/pds.sh"), "--filter", "heavy:"])
                self.assertEqual(cwd, root)
                self.assertEqual(env["BSKY_COMPAT_REPORT_DIR"], str(output))
                self.assertEqual(env["COMPAT_GROUP"], "heavy")
                self.assertFalse((output / "pds.json").exists())
                self.assertFalse((output / "pds-server.json").exists())
                (output / "pds-server.json").write_text('{"version": "0.4.55"}')
                return ci.subprocess.CompletedProcess(command, 0)

            with patch.object(ci, "ROOT", root), patch.object(ci.sys, "argv", ["ci.py", "bsky", "pds", "heavy"]), patch.object(ci.subprocess, "check_output", return_value="test\n"), patch.object(ci.subprocess, "run", side_effect=run):
                self.assertEqual(ci.main(), 0)
            record = json.loads((output / "run.json").read_text())
            self.assertEqual(record["report"], "pds.json")
            self.assertEqual(record["version"], "0.4.55")

    def test_failed_retry_does_not_reuse_a_successful_report(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            output = root / "target/compat/mstdn-gotosocial-core"
            output.mkdir(parents=True)
            (output / "atago.json").write_text('{"suites": []}')
            (output / "seed.json").write_text('{"instance": {"version": "stale"}}')
            with patch.object(ci, "ROOT", root), patch.object(ci.sys, "argv", ["ci.py", "mstdn", "gotosocial", "core"]), patch.object(ci.subprocess, "check_output", return_value="test\n"), patch.object(ci.subprocess, "run", return_value=ci.subprocess.CompletedProcess([], 1)):
                self.assertEqual(ci.main(), 1)
            self.assertFalse((output / "atago.json").exists())
            run = json.loads((output / "run.json").read_text())
            self.assertEqual(run["exit_code"], 1)
            self.assertNotIn("version", run)


class Reports(unittest.TestCase):
    def test_pds_report_includes_version_and_appview_skips(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            (root / "run.json").write_text(json.dumps({
                "client": "bsky", "server": "pds", "version": "0.4.55", "group": "core",
                "started_at": "2026-11-29T00:00:00Z", "exit_code": 0,
                "revision": "test", "atago": "atago v0.29.1", "report": "pds.json",
            }))
            (root / "pds.json").write_text(json.dumps({"suites": [{"scenarios": [
                {"name": "usable: login", "status": "passed"},
                {"name": "usable: timeline requires AppView", "status": "skipped"},
            ]}]}))
            text = results.render(root)
            self.assertIn("bsky | pds | 0.4.55", text)
            self.assertIn("usable: 1 passed, 1 skipped", text)

    def render(self, report=None, code=0):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            run = {"client": "msky", "server": "misskey", "version": "2025.12.0",
                   "group": "core", "started_at": "2026-11-28T12:00:00Z", "exit_code": code,
                   "revision": "abc123", "atago": "atago v0.29.1", "report": "atago.json"}
            (root / "run.json").write_text(json.dumps(run))
            if report is not None:
                (root / "atago.json").write_text(json.dumps(report))
            return results.render(root)

    def test_partial_failed_and_expected_failure_are_not_passes(self):
        report = {"suites": [{"scenarios": [
            {"name": "usable: read", "status": "passed"},
            {"name": "usable: renote", "status": "xfail"},
            {"name": "usable: missing", "status": "skipped"},
            {"name": "speed: timeline", "status": "failed", "duration_ms": 12345}], "failures": []}]}
        text = self.render(report, code=1)
        self.assertIn("1 passed, 1 skipped, 1 xfail", text)
        self.assertIn("heavy: not selected", text)
        self.assertIn("speed: 1 failed", text)
        self.assertIn("12345 | failed", text)
        self.assertIn("2025.12.0 | 2026-11-28 | core | 1", text)

    def test_missing_and_load_failure_reports_are_unverified(self):
        self.assertIn("unverified: missing or invalid report", self.render(code=1))
        self.assertIn("unverified: load failures", self.render({"load_failures": ["bad spec"], "suites": []}, code=1))

    def test_absent_job_artifacts_cannot_disappear_from_the_record(self):
        with tempfile.TemporaryDirectory() as temporary:
            text = results.render(Path(temporary), matrix.select("schedule"))
        self.assertEqual(text.count("unverified: no job artifact"), 18)

    def test_regeneration_preserves_history_and_is_idempotent(self):
        document = "Historical results\n" + results.START + "\nold\n" + results.END + "\nLimits\n"
        updated = results.update(document, "new results\n")
        self.assertTrue(updated.startswith("Historical results\n"))
        self.assertTrue(updated.endswith("\nLimits\n"))
        self.assertEqual(results.update(updated, "new results\n"), updated)


if __name__ == "__main__":
    unittest.main()
