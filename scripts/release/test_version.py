"""Mutation checks for the cross-file release contract, with no network."""
import importlib.util
from pathlib import Path
import shutil
import tempfile
import unittest

SPEC = importlib.util.spec_from_file_location("check_version", Path(__file__).with_name("check-version.py"))
version = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(version)
ROOT = Path(__file__).resolve().parents[2]


class Versions(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        files = ["Cargo.lock", "CHANGELOG.md"]
        for crate in version.CLIENTS.values():
            files.extend(f"crates/{crate}/{name}" for name in ("Cargo.toml", "CHANGELOG.md"))
        for name in files:
            dst = self.root / name
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(ROOT / name, dst)
        import tomllib
        self.release = tomllib.loads((self.root / "crates/terminal-kit/Cargo.toml").read_text(encoding="utf-8"))["package"]["version"]
        self.tag = f"v{self.release}"
        self.day = str(version.notes(self.root / "CHANGELOG.md", self.release)[0])

    def check(self, tag=None, toolchain="1.100.0"):
        return version.check(self.root, tag or self.tag, toolchain)

    def test_current_release(self):
        self.assertEqual(self.check(), self.release)

    def test_bad_tag_and_compiler(self):
        for tag in ["msky-" + self.tag, "mstdn-" + self.tag, "nstr-" + self.tag, "v9.9.9", self.release, "v01.2.3"]:
            with self.subTest(tag=tag), self.assertRaises(ValueError):
                self.check(tag)
        for compiler in ["stable", "1.89.0"]:
            with self.assertRaises(ValueError):
                self.check(toolchain=compiler)

    def test_every_manifest_lock_entry_and_changelog(self):
        for crate in version.CLIENTS.values():
            for name in [f"crates/{crate}/Cargo.toml", f"crates/{crate}/CHANGELOG.md", "Cargo.lock"]:
                path = self.root / name
                original = path.read_text(encoding="utf-8")
                old = f'name = "{crate}"\nversion = "{self.release}"' if name == "Cargo.lock" else self.release
                path.write_text(original.replace(old, old.replace(self.release, "9.9.9"), 1), encoding="utf-8", newline="\n")
                with self.subTest(crate=crate, file=name), self.assertRaises(ValueError):
                    self.check()
                path.write_text(original, encoding="utf-8", newline="\n")

    def test_normal_and_development_dependency_versions(self):
        for crate in list(version.CLIENTS.values())[:-1]:
            path = self.root / f"crates/{crate}/Cargo.toml"
            original = path.read_text(encoding="utf-8")
            for section in ["[dependencies]", "[dev-dependencies]"]:
                before, rest = original.split(section, 1)
                rest = rest.replace(f'version = "{self.release}"', 'version = "0.1.0"', 1)
                path.write_text(before + section + rest, encoding="utf-8", newline="\n")
                with self.subTest(crate=crate, section=section), self.assertRaisesRegex(ValueError, "dependency|dependencies"):
                    self.check()
            path.write_text(original, encoding="utf-8", newline="\n")

    def test_root_table_summary_link_and_date(self):
        path = self.root / "CHANGELOG.md"
        original = path.read_text(encoding="utf-8")
        mutations = [
            (f"| bsky | bluesky-terminal-client | {self.release} |", "| bsky | bluesky-terminal-client | 9.9.9 |"),
            ("### msky", "### missing"),
            ("crates/nostr-terminal-client/CHANGELOG.md", "missing.md"),
            (self.day, "2000-01-01"),
            (f"## [{self.release}] - {self.day}", f"## [9.9.9] - {self.day}\n\nNo changes\n\n## [{self.release}] - {self.day}"),
        ]
        for old, new in mutations:
            path.write_text(original.replace(old, new), encoding="utf-8", newline="\n")
            with self.subTest(mutation=old), self.assertRaises(ValueError):
                self.check()
        path.write_text(original, encoding="utf-8", newline="\n")

    def test_no_changes_is_allowed_but_must_agree(self):
        # Both sides are written here: the release in the tree may list
        # terminal-kit with changes or as No changes.
        crate = self.root / "crates/terminal-kit/CHANGELOG.md"
        crate.write_text(f"# Changelog\n\n## [Unreleased]\n\n## [{self.release}] - {self.day}\n\nNo changes\n", encoding="utf-8", newline="\n")
        path = self.root / "CHANGELOG.md"
        prefix, _ = path.read_text(encoding="utf-8").split("### terminal-kit", 1)
        path.write_text(prefix + "### terminal-kit\n\n- A change.\n\n[Details](crates/terminal-kit/CHANGELOG.md)\n", encoding="utf-8", newline="\n")
        with self.assertRaisesRegex(ValueError, "No changes disagrees"):
            self.check()
        path.write_text(prefix + "### terminal-kit\n\nNo changes\n\n[Details](crates/terminal-kit/CHANGELOG.md)\n", encoding="utf-8", newline="\n")
        self.check()
        crate.write_text(crate.read_text(encoding="utf-8").replace("No changes", ""), encoding="utf-8", newline="\n")
        with self.assertRaisesRegex(ValueError, "needs notes"):
            self.check()

    def test_prerelease(self):
        for path in self.root.rglob("*"):
            if path.is_file():
                path.write_text(path.read_text(encoding="utf-8").replace(self.release, self.release + "-rc.1"), encoding="utf-8", newline="\n")
        self.assertEqual(self.check(self.tag + "-rc.1"), self.release + "-rc.1")


if __name__ == "__main__":
    unittest.main()
