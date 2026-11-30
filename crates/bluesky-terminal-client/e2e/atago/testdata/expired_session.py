"""Write cfg/accounts/did_plc_me.json for SERVICE with an access token that expired in 2023.

The token is built here rather than written out in a spec, so no secret
scanner takes the fixture for a key. It is unsigned (its signature is the
literal "sig") and grants nothing.
"""

import base64
import json
import pathlib
import sys


def part(data):
    raw = json.dumps(data).encode()
    return base64.urlsafe_b64encode(raw).rstrip(b"=").decode()


folder = pathlib.Path("cfg/accounts")
folder.mkdir(parents=True, exist_ok=True)
session = {
    "service": sys.argv[1],
    "did": "did:plc:me",
    "handle": "me.test",
    "accessJwt": part({"alg": "ES256K"}) + "." + part({"exp": 1700000000}) + ".sig",
    "refreshJwt": "ref",
}
(folder / "did_plc_me.json").write_text(json.dumps(session), encoding="utf-8")
