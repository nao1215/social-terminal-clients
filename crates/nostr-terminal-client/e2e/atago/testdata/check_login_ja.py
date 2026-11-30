"""Check the account saved by the Japanese CLI and first-run login flows."""

import json
from pathlib import Path
import sys

key = Path(sys.argv[1]).resolve()
relay = sys.argv[2].rstrip("/") + "/"
account = json.loads(Path("login/accounts/main.json").read_text(encoding="utf-8"))
assert account == {
    "publicKey": "76c5012018add43f4d5b3842e479d47850333e4b86525946862477546eed7742",
    "keyFile": str(key),
    "bunker": None,
    "relays": [relay],
    "searchRelays": [relay],
}, account
assert Path("login/active-account").read_text(encoding="utf-8").strip() == "main"
# Both callers skip Windows: Unix permission repair is part of these flows.
assert key.stat().st_mode & 0o777 == 0o600
assert key.read_text(encoding="utf-8") == Path("cfg/key").read_text(encoding="utf-8")
