#!/usr/bin/env python3
"""Pass the mock's ephemeral authority to the real account selector."""
from pathlib import Path
import subprocess
import sys
from urllib.parse import urlsplit

client, username, *args = sys.argv[1:]
selector = '@' + username + '@' + urlsplit(Path('ready.txt').read_text()).netloc
if args == ['accounts', '--use']:
    command = [client, *args, selector]
else:
    command = [client, '-a', selector, *args]
raise SystemExit(subprocess.call(command))
