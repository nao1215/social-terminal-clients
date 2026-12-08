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
import shared_cli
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


class SharedCli(unittest.TestCase):
    def test_implicit_and_explicit_shared_options_fail(self):
        samples = [
            ("#[arg(short = 'n', long)] limit: usize,", 'limit'),
            ('''#[arg(\nlong = "output", short = 'o'\n)] destination: Option<PathBuf>,''', 'output'),
            ('#[arg(long)] pub(crate) info: bool,', 'info'),
        ]
        for text, name in samples:
            with self.subTest(name=name):
                self.assertEqual(list(shared_cli.handwritten(text)), [(1, name)])

    def test_builder_and_legacy_derive_cannot_reintroduce_copies(self):
        for text, name in [
            ('clap::Arg::new("count").long("limit")', "limit"),
            ('#[clap(long = "output")] destination: Option<PathBuf>,', "output"),
        ]:
            with self.subTest(text=text):
                self.assertEqual(list(shared_cli.handwritten(text)), [(1, name)])

    def test_groups_protocol_options_comments_and_literals_pass(self):
        text = '''
        #[command(flatten)] limit: LimitArgs<usize, 50>,
        #[command(flatten)] download: DownloadArgs,
        #[arg(long)] cursor: Option<String>,
        #[arg(long = "relay")] relays: Vec<String>,
        // #[arg(long)] info: bool,
        const EXAMPLE: &str = r#"#[arg(long)] output: String,"#;
        '''
        self.assertEqual(list(shared_cli.handwritten(text)), [])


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


class UnusedParameters(unittest.TestCase):
    def test_free_and_inherent_functions_require_a_reason(self):
        code = "fn free(_old: u8) {}\nimpl App { fn check(&self, _worker: &Worker) {} }"
        self.assertEqual([name for _, name in source.unused_parameters(code)], ["_old", "_worker"])

    def test_multiline_generics_and_anonymous_parameters(self):
        code = "async fn check<T: Copy>(\n _: T, _value: Option<(u8, u8)>,\n) {}"
        self.assertEqual([name for _, name in source.unused_parameters(code)], ["_", "_value"])

    def test_trait_methods_cfg_variants_and_reason_comments_pass(self):
        code = """
        trait Hook { fn call(_value: u8) {} }
        impl<T> Hook for T { fn call(_value: u8) {} }
        #[cfg(unix)] fn platform(_value: u8) {}
        #[cfg(windows)] fn platform(_value: u8) {}
        #[cfg(feature = "media")] fn feature_variant(_value: u8) {}
        #[cfg(not(feature = "media"))] fn feature_variant(_value: u8) {}
        // unused-parameter: Hold the guard until this call returns.
        fn hold(_guard: Guard) {}
        """
        self.assertEqual(list(source.unused_parameters(code)), [])

    def test_comments_strings_and_locals_are_not_parameters(self):
        code = '\n'.join(['// fn fake(_x: u8) {}', 'const S: &str = r#"fn fake(_x: u8) {}"#;',
                          'fn real() { let _guard: Guard = lock(); }'])
        self.assertEqual(list(source.unused_parameters(code)), [])

    def test_test_cfg_and_unrelated_comments_are_not_exemptions(self):
        code = '#[cfg(test)] fn helper(_x: u8) {}\n// unrelated\nfn other(_y: u8) {}'
        self.assertEqual(len(list(source.unused_parameters(code))), 2)


class Fixtures(unittest.TestCase):
    def check(self, files, manifest=""):
        import fixtures
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for name, content in files.items():
                path = root / name
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_text(content)
            return fixtures.check(root, manifest)

    def test_exact_paths_do_not_keep_another_crates_copy(self):
        files = {
            "crates/a/src/testdata/gps.png": "x",
            "crates/b/src/testdata/gps.png": "x",
            "crates/a/src/main.rs": 'include_bytes!("testdata/gps.png");',
        }
        self.assertEqual(self.check(files), ["crates/b/src/testdata/gps.png: no consumer"])

    def test_workspace_scripts_can_consume_crate_fixtures(self):
        files = {
            "crates/a/src/testdata/a": "x",
            "scripts/read.py": 'open("crates/a/src/testdata/a").read()',
        }
        self.assertEqual(self.check(files), [])

    def test_raw_include_is_relative_only_to_its_source(self):
        files = {
            "crates/a/src/testdata/a": "x",
            "crates/a/testdata/a": "x",
            "crates/a/src/main.rs": 'include_bytes!(r#"testdata/a"#);',
        }
        self.assertEqual(self.check(files), ["crates/a/testdata/a: no consumer"])

    def test_atago_paths_imports_and_fuzz_exclusion(self):
        files = {
            "crates/a/e2e/atago/testdata/relay.py": "import helper\n",
            "crates/a/e2e/atago/testdata/helper.py": "pass",
            "crates/a/e2e/atago/testdata/photo.png": "x",
            "crates/a/e2e/atago/a.atago.yaml": 'command: python3 "${specdir}/testdata/relay.py"\nbody_file: testdata/photo.png',
            "crates/a/fuzz/corpus/testdata/unused": "x",
        }
        self.assertEqual(self.check(files), [])

    def test_comments_docs_and_bare_names_do_not_keep_files(self):
        files = {
            "crates/a/src/testdata/gps.png": "x",
            "crates/a/src/main.rs": '// include_bytes!("testdata/gps.png");\nconst S: &str = "gps.png";',
            "crates/a/README.md": "src/testdata/gps.png",
        }
        self.assertEqual(len(self.check(files)), 1)

    def test_walked_directories_keep_children_but_named_directories_do_not(self):
        base = {"crates/a/src/testdata/sub/a": "x"}
        self.assertEqual(self.check(base | {"crates/a/src/main.rs": 'std::fs::read_dir("src/testdata")'}), [])
        self.assertEqual(len(self.check(base | {"crates/a/src/main.rs": 'Path::new("src/testdata")'})), 1)

    def test_glob_paths_and_relative_python_imports(self):
        files = {
            "crates/a/src/testdata/sub/a.json": "x",
            "crates/a/src/testdata/sub/b.png": "x",
            "crates/a/scan.py": 'from pathlib import Path\nfiles = Path("src/testdata").rglob("*.json")',
        }
        self.assertEqual(self.check(files), ["crates/a/src/testdata/sub/b.png: no consumer"])

    def test_trailing_comments_cannot_keep_an_orphan(self):
        files = {
            "crates/a/e2e/atago/testdata/photo.png": "x",
            "crates/a/e2e/atago/a.atago.yaml": 'command: echo done # body_file: testdata/photo.png',
        }
        self.assertEqual(len(self.check(files)), 1)

    def test_manifest_requires_a_consumer_reason_and_existing_file(self):
        files = {"crates/a/src/testdata/a": "x", "crates/a/src/main.rs": "fn main() {}"}
        entry = '[[exception]]\npath = "crates/a/src/testdata/a"\nconsumer = "crates/a/src/main.rs"\nreason = "A generated filename is used by the test."\n'
        self.assertEqual(self.check(files, entry), [])
        self.assertTrue(self.check(files, entry.replace('reason = "A generated filename is used by the test."', 'reason = ""')))
        self.assertTrue(self.check(files, entry.replace('testdata/a', 'testdata/missing')))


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

    def test_any_release(self):
        for version in ["atago v0.31.0", "atago v0.33.1", "atago v1.0.0"]:
            with self.subTest(version=version):
                self.assertEqual(self.check(version), (0, True))

    def test_dev_builds_require_opt_in(self):
        for version in ["atago dev", "atago v0.29.0-dev", "atago v0.33.1-3-gabcdef"]:
            with self.subTest(version=version):
                self.assertEqual(self.check(version), (1, False))

    def test_override_is_an_exact_version(self):
        self.assertEqual(self.check("atago dev", "atago dev"), (0, True))
        self.assertEqual(self.check("atago dev", "atago v0.29.0-dev"), (1, False))



class DuplicateRatchet(unittest.TestCase):
    def check(self, current=None, limits=None, entries=None):
        import duplicates
        clone = {"fingerprint": "known", "lines": 12,
                 "firstFile": {"name": "a.rs", "start": 1, "end": 13},
                 "secondFile": {"name": "b.rs", "start": 4, "end": 16}}
        return duplicates.check(
            {"duplicates": [clone], "statistics": {"total": {"clones": 1, "duplicatedLines": 12}}},
            {"known": 1}, {fp: 1 for fp in ({"known"} if current is None else current)},
            {"limits": limits or {"clones": 1, "duplicated_lines": 12},
             "clone": entries if entries is not None else [{"fingerprint": "known", "owner": "CLI", "reason": "Protocol adapters", "remove_when": "Adapters share a contract"}]})

    def test_new_clone(self):
        self.assertTrue(any("new" in e for e in self.check({"known", "new"})))

    def test_grown_count(self):
        self.assertTrue(any("clones" in e for e in self.check(limits={"clones": 0, "duplicated_lines": 12})))

    def test_grown_lines(self):
        self.assertTrue(any("duplicated_lines" in e for e in self.check(limits={"clones": 1, "duplicated_lines": 11})))

    def test_stale_fingerprint(self):
        self.assertTrue(any("stale" in e for e in self.check(set())))

    def test_missing_reason(self):
        self.assertTrue(any("reason" in e for e in self.check(entries=[{"fingerprint": "known", "owner": "CLI", "remove_when": "Shared contract"}])))

    def test_an_existing_fingerprint_cannot_gain_an_occurrence(self):
        import duplicates
        report = {"duplicates": [], "statistics": {"total": {"clones": 2, "duplicatedLines": 24}}}
        manifest = {"limits": {"clones": 10, "duplicated_lines": 100}, "clone": [
            {"fingerprint": "known", "owner": "CLI", "reason": "Adapters", "remove_when": "Shared contract"}]}
        self.assertTrue(any("occurrence" in e for e in duplicates.check(report, {"known": 1}, {"known": 2}, manifest)))

    def test_unchanged_passes(self):
        self.assertEqual(self.check(), [])


class FunctionRatchet(unittest.TestCase):
    def test_new_and_growing_functions_fail(self):
        import function_length
        self.assertTrue(function_length.check({"a::f": 201}, {}))
        self.assertTrue(function_length.check({"a::f": 202}, {"a::f": 201}))
        self.assertEqual(function_length.check({"a::f": 200}, {}), [])
        self.assertEqual(function_length.check({"a::f": 201}, {"a::f": 202}), [])

    def test_stale_entry_fails(self):
        import function_length
        self.assertTrue(function_length.check({}, {"gone": 201}))

    def test_parser_ignores_braces_in_literals_and_counts_physical_lines(self):
        import function_length
        text = 'impl A {\nfn f() {\nlet s = r#"}"#; /* { */\n}\n}\nimpl B { fn f() {} }'
        found = function_length.functions(text)
        self.assertEqual(sorted(found.values()), [1, 3])
        self.assertEqual(len(found), 2)

    def test_const_generic_braces_do_not_hide_a_long_function(self):
        import function_length
        text = 'fn f<const N: usize = { 1 }>() {\n' + 'run();\n' * 200 + '}\n'
        self.assertEqual(function_length.functions(text), {"f": 202})



class LayerRules(unittest.TestCase):
    def check(self, text, exceptions=(), name="crates/demo/src/cli/mod.rs"):
        import layers
        return layers.check({name: text}, list(exceptions))

    def test_forbidden_import_and_qualified_reference(self):
        for text in ["use crate::tui::text;", "fn f() { crate::tui::text::drawable(s); }", "use crate::{tui::text as t, api};"]:
            self.assertTrue(self.check(text), text)

    def test_allowed_import_and_tests(self):
        self.assertEqual(self.check('use terminal_kit::text; // crate::tui::text\n#[cfg(test)] mod tests { use crate::tui::text; }'), [])

    def test_listed_and_stale_exception(self):
        import layers
        files = {"crates/demo/src/tui/app/arrivals.rs": "fn run() { Client::new(config); }"}
        violation = layers.violations(files)[0]
        entry = {**violation, "reason": "Move arrivals into a worker later"}
        self.assertEqual(layers.check(files, [entry]), [])
        self.assertTrue(any("stale" in e for e in layers.check({}, [entry])))
        self.assertTrue(layers.check(files, [{**entry, "reason": ""}]))

    def test_http_constructor_alias_and_api_output(self):
        self.assertTrue(self.check('use ureq::Agent as Http; fn f() { Http::new_with_defaults(); }', name="crates/demo/src/tui/view.rs"))
        self.assertTrue(self.check('use crate::cli::output;', name="crates/demo/src/api/mod.rs"))
        self.assertEqual(self.check('use crate::api::Client; fn f(c: &Client) {}', name="crates/demo/src/tui/app.rs"), [])

    def test_app_impl_outside_app_file_and_relative_tui_import(self):
        self.assertTrue(self.check('impl App { fn f() { ureq::Agent::new_with_defaults(); } }', name="crates/demo/src/tui/extras.rs"))
        self.assertTrue(self.check('use super::tui::text;', name="crates/demo/src/cli.rs"))



class PublicConsumers(unittest.TestCase):
    def check(self, code, exceptions=()):
        import public_api_consumers
        return public_api_consumers.check(
            "pub fn terminal_kit::download::save_file()", {"crates/demo/src/main.rs": code}, list(exceptions))

    def test_product_consumer_and_alias(self):
        self.assertEqual(self.check("fn f() { terminal_kit::download::save_file(); }"), [])
        self.assertEqual(self.check("use terminal_kit::download::{save_file as save}; fn f() { save(); }"), [])

    def test_test_only_and_unrelated_names_do_not_count(self):
        for code in ['#[cfg(test)] mod tests { fn f() { terminal_kit::download::save_file(); } }', 'fn save_file() {}', '// terminal_kit::download::save_file()', 'use unrelated::download; fn f() { download::save_file(); }']:
            self.assertTrue(self.check(code), code)

    def test_reason_and_stale_exception(self):
        entry = {"item": "terminal_kit::download::save_file", "reason": "External compatibility until next major release"}
        self.assertEqual(self.check("", [entry]), [])
        self.assertTrue(self.check("", [{**entry, "reason": ""}]))
        self.assertTrue(self.check("terminal_kit::download::save_file();", [entry]))

    def test_aliases_do_not_leak_between_files(self):
        import public_api_consumers as p
        files = {"crates/demo/src/a.rs": "use terminal_kit::download::save_file;",
                 "crates/demo/src/b.rs": "fn save_file() {} fn f() { save_file(); }"}
        self.assertTrue(p.check("pub fn terminal_kit::download::save_file()", files, []))

    def test_reexport_in_client_module(self):
        import public_api_consumers as p
        files = {"crates/demo/src/shared.rs": "pub(crate) use terminal_kit::download as files;",
                 "crates/demo/src/main.rs": "fn f() { crate::shared::files::save_file(); }"}
        self.assertEqual(p.check("pub fn terminal_kit::download::save_file()", files, []), [])

    def test_struct_fields_are_product_use(self):
        import public_api_consumers as p
        self.assertEqual(p.check("pub terminal_kit::post::Post::emoji: Vec<String>",
            {"crates/demo/src/main.rs": "fn f() { terminal_kit::post::Post { emoji: vec![] }; }"}, []), [])

    def test_dead_import_does_not_count(self):
        self.assertTrue(self.check("use terminal_kit::download::save_file;"))


if __name__ == "__main__":
    unittest.main()
