"""Create a local browser recorder or an OAuth callback launcher for this OS."""
from pathlib import Path
import os
import sys
from textwrap import dedent

mode = sys.argv[1]
script = Path("browser.py")
if mode == "oauth":
    script.write_text(dedent('''\
        import sys
        import urllib.parse
        import urllib.request

        query = urllib.parse.parse_qs(urllib.parse.urlsplit(sys.argv[1]).query)
        callback = query["redirect_uri"][0]
        assert urllib.parse.urlsplit(callback).hostname == "127.0.0.1", callback
        url = callback + "?" + urllib.parse.urlencode({
            "code": "e2e-loopback-code", "state": query["state"][0],
        })
        urllib.request.urlopen(url, timeout=10).read()
        '''), encoding="utf-8")
else:
    script.write_text(dedent('''\
        import sys
        from pathlib import Path

        Path("opened.txt").write_text(sys.argv[1], encoding="utf-8")
        '''), encoding="utf-8")
launcher = Path("browser.cmd" if os.name == "nt" else "browser.sh")
if os.name == "nt":
    launcher.write_text('@echo off\npython3 "%~dp0browser.py" "%~1"\n')
else:
    launcher.write_text('#!/bin/sh\nexec python3 "$(dirname "$0")/browser.py" "$1"\n')
    launcher.chmod(0o755)
Path("browser-path.txt").write_text(str(launcher.resolve()), encoding="utf-8")
