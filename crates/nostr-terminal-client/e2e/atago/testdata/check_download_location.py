"""Check download paths and bytes using only the local picture fixture."""
import json
import os
from pathlib import Path
import subprocess
import sys

mode = sys.argv[1]
folder = Path.home() / "Downloads" / "nstr"
if mode == "cli":
    events = json.loads(Path("seed.json").read_text(encoding="utf-8"))
    note = next(e for e in events if e["content"].startswith("local picture"))
    for options, expected in [([], folder), (["-o", "chosen"], Path("chosen"))]:
        result = subprocess.run(
            ["nstr", "download", note["id"], "--json", *options],
            capture_output=True, text=True, encoding="utf-8", check=False,
        )
        assert result.returncode == 0, result.stderr
        files = [json.loads(line) for line in result.stdout.splitlines()]
        assert len(files) == 2, files
        for saved in files:
            path = Path(saved["path"])
            assert path.parent.resolve() == expected.resolve(), saved
            assert path.read_bytes().startswith(b"\x89PNG"), saved
elif mode == "tui":
    assert len(list(folder.glob("*.png"))) == 2, list(folder.glob("*"))
    assert not (Path(os.environ["NSTR_CONFIG_DIR"]) / "downloads").exists()
else:
    raise AssertionError(mode)
print("checked " + mode + " download location")
