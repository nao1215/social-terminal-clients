#!/usr/bin/env python3
"""Tests of the rule scripts: each catches what it is for and lets the rest through."""

import contextlib
import io
import os
import subprocess
import sys
import tempfile
import textwrap
import tomllib
import unittest
from pathlib import Path
from unittest.mock import patch

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import cli  # noqa: E402
import docs  # noqa: E402
import docs_features
import e2e_docs  # noqa: E402
import source  # noqa: E402
import trailers  # noqa: E402


def docs_errors(text, name="README.md"):
    with tempfile.TemporaryDirectory() as tmp:
        path = Path(tmp) / name
        path.write_text(textwrap.dedent(text), encoding="utf-8")
        errors = []
        # Treat the sample directory as a checkout even when TMPDIR is in this repo.
        with patch.object(docs, "ROOT", Path(tmp)):
            docs.check(path, errors)
        return errors


class Docs(unittest.TestCase):
    def test_a_pages_front_matter_is_not_prose(self):
        page = "---\ntitle: Install\ndescription: How to install it.\n---\n\nOne line.\n"
        self.assertEqual(docs_errors(page, "install.md"), [])
        self.assertEqual(len(docs_errors(page + "wraps.\n", "install.md")), 1)

    def test_bold_and_a_broken_paragraph_fail(self):
        errors = docs_errors("This is **loud** and\nwraps.\n")
        self.assertEqual(len(errors), 2)
        self.assertIn("bold", errors[0])
        self.assertIn("one line", errors[1])

    def test_lists_tables_code_and_headings_pass(self):
        text = """\
        # Title

        - an item
          that goes on
        | a | b |
        |---|---|

        ```sh
        echo **x**
        ```

        One paragraph on one line with `**` in code.
        """
        self.assertEqual(docs_errors(text), [])

    def test_a_readme_says_what_exists(self):
        self.assertEqual(len(docs_errors("Videos are coming soon.\n")), 1)
        self.assertEqual(len(docs_errors("It works the same as bsky.\n")), 1)
        self.assertEqual(docs_errors("Videos play in the terminal.\n"), [])

    def test_unreleased_may_say_what_is_on_its_way(self):
        text = "# Changelog\n\n## [Unreleased]\n\n- Planned: a thing\n"
        self.assertEqual(docs_errors(text, "CHANGELOG.md"), [])

    def test_the_root_readme_links_to_no_crate_readme(self):
        self.assertEqual(len(docs_errors("See [bsky](crates/bluesky-terminal-client/README.md).\n")), 1)
        self.assertEqual(len(docs_errors("See [it](https://github.com/nao1215/social-terminal-clients/blob/main/crates/x/README.md).\n")), 1)
        self.assertEqual(docs_errors("See [CONTRIBUTING.md](CONTRIBUTING.md).\n"), [])


class Source(unittest.TestCase):
    def test_an_allow_spread_over_lines_or_inside_cfg_attr_fails(self):
        text = textwrap.dedent("""\
            #[cfg_attr(
                not(windows),
                allow(
                    dead_code,
                    reason = "only windows"
                )
            )]
            fn a() {}
            #![expect(unused_imports)]
            """)
        self.assertEqual(list(source.silenced(text)), [(3, "dead_code"), (9, "unused_imports")])

    def test_other_lints_and_lints_named_in_text_pass(self):
        text = textwrap.dedent("""\
            #[allow(clippy::too_many_lines)]
            #[doc = "allow(dead_code)"]
            #[allow(clippy::large_enum_variant, reason = "unused, dead_code ]")]
            fn a() {}
            """)
        self.assertEqual(list(source.silenced(text)), [])


class TestingLinks(unittest.TestCase):
    def test_root_readme_allows_only_testing_evidence(self):
        self.assertEqual(docs_errors("See [scenarios](doc/e2e/) and [results](doc/compat.md).\n"), [])
        self.assertEqual(len(docs_errors("See [other](doc/other.md).\n")), 1)


class Trailers(unittest.TestCase):
    def scan(self, text):
        errors = []
        trailers.scan("msg", text, errors)
        return errors

    def test_co_author_and_session_lines_fail(self):
        msg = "fix: x\n\nCo-Authored-By: Someone <a@b>\nClaude-Session: https://claude.ai/code/session_1\n"
        self.assertEqual(len(self.scan(msg)), 3)

    def test_a_bots_own_co_author_line_passes(self):
        msg = "build(deps): bump x\n\nCo-authored-by: dependabot[bot] <1+dependabot[bot]@users.noreply.github.com>\n"
        self.assertEqual(self.scan(msg), [])


class Help(unittest.TestCase):
    HELP = textwrap.dedent(
        """\
        Usage: x [OPTIONS] [COMMAND]

        Commands:
          timeline  The timeline [alias: tl]
          help      Print this message

        Options:
          -n, --limit <LIMIT>
                  How many

                  - home: possible value that is not a flag
              --json
                  Print JSON
          -h, --help
                  Print help
        """
    )

    def test_commands_aliases_and_flags_are_read_from_long_help(self):
        commands, flags = cli.parse_help(self.HELP)
        self.assertEqual(commands, {"timeline": ["tl"]})
        self.assertEqual(flags, {"--limit": ("-n", True), "--json": (None, False)})

    def test_surface_keeps_child_flags_and_value_arity(self):
        tree = {(): ([], {"--relay": (None, True)}, {}, []),
                ("note",): ([], {"--relay": (None, True), "--json": (None, False)}, {}, [])}
        self.assertEqual(cli.surface(tree), ["--relay <VALUE>", "note", "note --json", "note --relay <VALUE>"])

    def test_parity_checks_command_short_name_and_value(self):
        contract = {"commands": [{"path": "thread", "flags": {"--limit": {"short": "-n", "value": True}}}]}
        for tree, fragment in [({}, "missing command"),
                               ({("thread",): ([], {}, {}, [])}, "missing --limit"),
                               ({("thread",): ([], {"--limit": (None, True)}, {}, [])}, "expected"),
                               ({("thread",): ([], {"--limit": ("-n", False)}, {}, [])}, "expected")]:
            errors = []
            cli.check_parity({"x": tree}, contract, errors)
            self.assertTrue(any(fragment in e for e in errors), errors)
        errors = []
        cli.check_parity({"x": {("thread",): ([], {"--limit": ("-n", True)}, {}, [])}}, contract, errors)
        self.assertEqual(errors, [])

    def test_parity_exceptions_are_exact_and_require_reasons(self):
        tree = {("note",): ([], {"--relay": (None, True)}, {}, [])}
        contract = {"commands": [{"path": "note", "flags": {}}]}
        errors = []
        cli.check_parity({"nstr": tree}, contract, errors)
        self.assertTrue(any("unexpected --relay" in e for e in errors))
        exception = {"client": "nstr", "path": "note", "flag": "--relay", "value": True,
                     "reason": "Nostr reads from user-selected relays"}
        contract["exceptions"] = [exception]
        errors = []
        cli.check_parity({"nstr": tree}, contract, errors)
        self.assertEqual(errors, [])
        exception["reason"] = ""
        errors = []
        cli.check_parity({"nstr": tree}, contract, errors)
        self.assertTrue(any("reason" in e for e in errors))
        exception["reason"] = "Nostr relays"
        exception["path"] = "thread"
        errors = []
        cli.check_parity({"nstr": tree}, contract, errors)
        self.assertTrue(any("unexpected --relay" in e for e in errors))

    def test_coverage_uses_the_child_flag_arity(self):
        tree = {(): ([], {"--mode": (None, True)}, {"group": []}, []),
                ("group",): ([], {"--mode": (None, False)}, {"leaf": []}, []),
                ("group", "leaf"): ([], {}, {}, [])}
        with patch.object(cli, "spec_commands", return_value=[("x group --mode leaf", False)]):
            paths, _ = cli.covered("x", tree, "crate")
        self.assertIn(("group", "leaf"), paths)

    def test_parity_maps_status_and_checks_download_info(self):
        contract = {"commands": [
            {"path": "note", "paths": {"mstdn": "status"}, "flags": {}},
            {"path": "download", "flags": {"--info": {"value": False}}}]}
        trees = {"msky": {("note",): ([], {}, {}, []), ("download",): ([], {}, {}, [])},
                 "mstdn": {("status",): ([], {}, {}, []),
                           ("download",): ([], {"--info": (None, False)}, {}, [])}}
        errors = []
        cli.check_parity(trees, contract, errors)
        self.assertEqual(errors, ["parity: msky download missing --info"])

    def test_default_checks_include_parity(self):
        with patch("sys.argv", ["cli.py"]), \
             patch.object(Path, "exists", return_value=True), \
             patch.object(cli, "walk", return_value={}), \
             patch.object(cli, "hidden_items", return_value=[]), \
             patch.object(cli, "check_surface"), \
             patch.object(cli, "check_usecases"), \
             patch.object(cli, "check_e2e"), \
             patch.object(cli, "check_parity") as parity:
            self.assertEqual(cli.main(), 0)
        parity.assert_called_once()
        self.assertEqual(set(parity.call_args.args[0]), {"bsky", "msky", "mstdn", "nstr"})

    def test_an_item_added_without_its_use_fails(self):
        errors, warnings = [], []
        usecases = {"x": {"old": {"usecase": "", "without": ""}, "new": {"usecase": "", "without": ""}}}
        orig = cli.base_items
        cli.base_items = lambda client, base: {"old", "gone"}
        try:
            cli.check_usecases("x", ["old", "new"], "base", usecases, errors, warnings)
        finally:
            cli.base_items = orig
        self.assertEqual(len(errors), 2)
        self.assertTrue(all('"x new"' in e for e in errors))

    def test_an_item_added_with_its_use_passes(self):
        errors, warnings = [], []
        usecases = {"x": {"new": {"usecase": "a script reads it", "without": "it reads the page by hand"}}}
        orig = cli.base_items
        cli.base_items = lambda client, base: set()
        try:
            cli.check_usecases("x", ["new"], "base", usecases, errors, warnings)
        finally:
            cli.base_items = orig
        self.assertEqual(errors, [])


class FeatureCoverage(unittest.TestCase):
    CLIENTS = {name: {"crate": name, "tui": True} for name in ("bsky", "msky", "mstdn", "nstr")}

    def errors(self, body, supported=None, heading="Paging"):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "page.md").write_text(body, encoding="utf-8")
            features = {"paging": {"flag": "--cursor", "page": "page.md", "heading": heading}}
            surfaces = {name: {"search --cursor"} if supported is None or name in supported else set() for name in self.CLIENTS}
            return docs_features.check(root, features, surfaces, self.CLIENTS)

    def test_reviewed_three_client_section_fails_even_if_msky_is_elsewhere(self):
        body = "---\ntitle: Commands\ndescription: msky\n---\n## Paging\n`bsky`, `mstdn` and `nstr` accept --cursor.\n## Login\nmsky accepts --cursor too.\n"
        self.assertEqual(len(self.errors(body)), 1)
        self.assertIn("missing clients: msky", self.errors(body)[0])

    def test_all_implementing_clients_pass_in_prose_tables_and_examples(self):
        body = "## Paging\n`bsky` and `msky` continue.\n| mstdn | cursor |\n```sh\nnstr search tag --cursor TOKEN\n```\n"
        self.assertEqual(self.errors(body), [])

    def test_client_without_feature_fails(self):
        errors = self.errors("## Paging\nbsky msky mstdn nstr\n", {"bsky", "mstdn", "nstr"})
        self.assertEqual(len(errors), 1)
        self.assertIn("clients without this feature: msky", errors[0])

    def test_metadata_comments_links_and_partial_names_do_not_count(self):
        for mention in ("<!-- msky -->", "[help](/msky/)", "msky-extra", "not_msky"):
            with self.subTest(mention=mention):
                body = f"---\ntitle: Downloads\ndescription: msky\n---\nbsky mstdn nstr {mention}\n"
                self.assertIn("missing clients: msky", self.errors(body, heading="Downloads")[0])

    def test_heading_scope_includes_children_but_not_siblings(self):
        body = "## Paging\nbsky\n### Examples\nmsky mstdn\n```sh\n## Not a heading\n```\n### More\nnstr\n## Login\n"
        self.assertEqual(self.errors(body), [])
        self.assertIn("missing clients: nstr", self.errors(body.replace("### More", "## More"))[0])

    def test_missing_or_ambiguous_heading_fails(self):
        for body in ("## Elsewhere\nbsky msky mstdn nstr", "## Paging\nbsky msky mstdn nstr\n## Paging\n"):
            with self.subTest(body=body):
                self.assertIn("must occur exactly once", self.errors(body)[0])

    def test_committed_surface_and_help_select_clients_by_command_path(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            saved = root / "doc/cli-surface"
            saved.mkdir(parents=True)
            (saved / "msky.txt").write_text("# comment\ndownload\nauthor --info\nthread --limit (-n)\n")
            clients = {"msky": self.CLIENTS["msky"]}
            fallback = docs_features.load_surfaces(root, clients, root)
            feature = {"command": "download", "flag": "--info"}
            self.assertEqual(docs_features.implementing(feature, fallback, clients), set())
            self.assertIn("thread --limit", fallback["msky"])
            (root / "msky").touch()
            tree = {(): ([], {"--info": (None, False)}, {}, []), ("download",): ([], {"--info": (None, False)}, {}, [])}
            with patch.object(cli, "walk", return_value=tree) as walk:
                built = docs_features.load_surfaces(root, clients, root)
                walk.assert_called_once()
                self.assertEqual(docs_features.implementing(feature, built, clients), {"msky"})
                walk.reset_mock()
                self.assertEqual(docs_features.load_surfaces(root, clients, root, committed=True), fallback)
                walk.assert_not_called()
            with patch.object(cli, "walk", side_effect=SystemExit("bad help")):
                with self.assertRaisesRegex(SystemExit, "bad help"):
                    docs_features.load_surfaces(root, clients, root)
            (root / "msky").unlink()
            with self.assertRaisesRegex(ValueError, "not built"):
                docs_features.load_surfaces(root, clients, root, require_built=True)

    def test_non_cli_features_require_explicit_evidence(self):
        self.assertEqual(docs_features.implementing({"tui": True}, {}, self.CLIENTS), set(self.CLIENTS))
        for feature in ({}, {"clients": ["msky"]}, {"clients": ["typo"], "evidence": "config.rs"}):
            with self.subTest(feature=feature), self.assertRaises(ValueError):
                docs_features.implementing(feature, {}, self.CLIENTS)

    def test_repository_pages_cover_the_committed_features(self):
        clients = tomllib.loads(cli.CLIENTS.read_text(encoding="utf-8"))
        features = tomllib.loads(docs_features.MANIFEST.read_text(encoding="utf-8"))["features"]
        surfaces = docs_features.load_surfaces(docs_features.ROOT, clients, docs_features.ROOT / "target/debug", committed=True)
        self.assertEqual(docs_features.check(docs_features.ROOT, features, surfaces, clients), [])


class FastScript(unittest.TestCase):
    def test_fast_sh_fails_on_a_trailer(self):
        with tempfile.NamedTemporaryFile("w", suffix=".txt", delete=False, encoding="utf-8") as f:
            f.write("fix: x\n\nClaude-Session: https://claude.ai/code/session_1\n")
        out = subprocess.run(["bash", str(HERE / "fast.sh"), f.name], capture_output=True, text=True, check=False)
        Path(f.name).unlink()
        self.assertEqual(out.returncode, 1)
        self.assertIn("Claude-Session", out.stderr)


class RunnerVersion(unittest.TestCase):
    def check(self, version, override=None):
        environment = {} if override is None else {"STC_E2E_DOCS_ATAGO_VERSION": override}
        with patch.dict(os.environ, environment, clear=True), \
             patch("sys.argv", ["e2e_docs.py"]), \
             patch.object(e2e_docs.subprocess, "check_output", return_value=version), \
             patch.object(e2e_docs, "generate") as generate, \
             patch.object(e2e_docs, "tree", return_value={}), \
             contextlib.redirect_stdout(io.StringIO()), \
             contextlib.redirect_stderr(io.StringIO()):
            try:
                result = e2e_docs.main()
            except SystemExit as error:
                result = error.code
            return result, generate.called

    def test_pinned_release(self):
        self.assertEqual(self.check("atago v0.29.1"), (0, True))

    def test_old_release_and_dev_require_opt_in(self):
        for version in ["atago v0.29.0", "atago dev", "atago v0.29.0-dev"]:
            with self.subTest(version=version):
                self.assertEqual(self.check(version), (1, False))

    def test_override_is_an_exact_version(self):
        self.assertEqual(self.check("atago dev", "atago dev"), (0, True))
        self.assertEqual(self.check("atago dev", "atago v0.29.0-dev"), (1, False))


if __name__ == "__main__":
    unittest.main()
