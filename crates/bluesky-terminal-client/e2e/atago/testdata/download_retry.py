"""Add changing responses to atago's static loopback HLS fixtures.

Atago v0.29.1 routes cannot return a sequence of statuses. This local proxy
fails the middle segment twice and the variant playlist once, then forwards
the successful response from the atago mock. No external address is accepted.
"""

import json
import os
from pathlib import Path
import socketserver
import subprocess
import sys
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from threading import Thread
from urllib.error import HTTPError
from urllib.parse import urlsplit
from urllib.request import ProxyHandler, build_opener

upstream = sys.argv[1]
assert urlsplit(upstream).hostname == "127.0.0.1"
opener = build_opener(ProxyHandler({}))


class Server(ThreadingHTTPServer):
    def server_bind(self):
        socketserver.TCPServer.server_bind(self)
        self.server_name, self.server_port = self.server_address


class Handler(BaseHTTPRequestHandler):
    counts = {}

    def do_GET(self):
        path = urlsplit(self.path).path
        self.counts[path] = self.counts.get(path, 0) + 1
        status, data = 200, b""
        if path == "/middle.ts" and self.counts[path] <= 2:
            status = 502
        elif path == "/high.m3u8" and self.counts[path] == 1 and os.environ.get("BSKY_E2E_FIXTURE_PLAYLIST_RETRY", "1") == "1":
            status = 503
        else:
            try:
                with opener.open(upstream + self.path, timeout=5) as response:
                    data = response.read()
            except HTTPError as error:
                status, data = error.code, error.read()
            if path == "/xrpc/app.bsky.feed.getPosts":
                data = data.replace(upstream.encode(), local.encode())
        self.send_response(status)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *_args):
        pass


server = Server(("127.0.0.1", 0), Handler)
local = f"http://127.0.0.1:{server.server_port}"
account = Path(os.environ["BSKY_CONFIG_DIR"]) / "accounts/did_plc_me.json"
session = json.loads(account.read_text())
session["service"] = local
account.write_text(json.dumps(session))
Thread(target=server.serve_forever, daemon=True).start()
try:
    result = subprocess.run(sys.argv[2:], check=False)
    Path("retry-counts.json").write_text(json.dumps(Handler.counts))
finally:
    server.shutdown()
    server.server_close()
sys.exit(result.returncode)
