"""The shared cache fetches each successful avatar only once across views."""
import json
from pathlib import Path
requests = [json.loads(line) for line in Path("images.jsonl").read_text().splitlines()]
assert set(requests) == {"/alice.png", "/bob.png", "/missing.png", "/preview.png"}, requests
for name in ("/alice.png", "/bob.png", "/preview.png"):
    assert requests.count(name) == 1, requests
