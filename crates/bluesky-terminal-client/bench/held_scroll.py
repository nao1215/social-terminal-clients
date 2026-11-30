#!/usr/bin/env python3
"""Hold j in the client's timeline and report how far it got: what a user
feels as the list stopping at its end while the next page loads.

    python3 bench/held_scroll.py BSKY SERVER_MS SECONDS [RUNS]

A stand-in server answers each timeline page of 50 posts after SERVER_MS.
Once the first post is drawn, j is sent every 33 ms (a held key, about 30
posts a second) for SECONDS. Prints, as JSON, the highest post number drawn
in each run and their median. With no stops at the end of a page the
selection would move 30 posts a second; every second the list waits for a
page shows as about 30 posts fewer.
"""

import fcntl
import json
import os
import pty
import re
import select
import statistics
import struct
import sys
import tempfile
import termios
import threading
import time
import unicodedata
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qs, urlsplit

PAGE = 50


def post(i):
    author = {"did": f"did:plc:a{i % 20}", "handle": f"author{i % 20}.test",
              "viewer": {"following": f"at://did:plc:me/app.bsky.graph.follow/{i % 20}"}}
    return {"uri": f"at://did:plc:a{i % 20}/app.bsky.feed.post/p{i}", "cid": f"c{i}",
            "author": author,
            "record": {"text": f"POST-{i}-END 投稿 👨‍👩‍👧", "createdAt": "2026-09-20T10:00:00.000Z"},
            "indexedAt": "2026-09-20T10:00:00.000Z"}


def handler(delay):
    class Handler(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_GET(self):
            url = urlsplit(self.path)
            if url.path.endswith("getTimeline"):
                time.sleep(delay)
                start = int(parse_qs(url.query).get("cursor", ["0"])[0])
                body = {"feed": [{"post": post(i)} for i in range(start, start + PAGE)],
                        "cursor": str(start + PAGE)}
            else:
                body = {"notifications": [], "preferences": [], "feeds": []}
            data = json.dumps(body).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

    return Handler


class Screen:
    """Just enough of a terminal to read what is on it: cursor moves (CSI
    row;col H), printed text, and wide characters taking two cells. Colors
    and other sequences are skipped. ratatui writes only the cells that
    changed, so the output stream alone does not hold whole lines."""

    def __init__(self, rows, cols):
        self.rows, self.cols = rows, cols
        self.cells = [[" "] * cols for _ in range(rows)]
        self.row = self.col = 0
        self.pending = ""

    def feed(self, data):
        text = self.pending + data.decode("utf-8", "replace")
        self.pending = ""
        i = 0
        while i < len(text):
            c = text[i]
            if c == "\x1b":
                m = re.compile(r"\x1b(\[[0-9;?]*[ -/]*[@-~]|\][^\x07\x1b]*(\x07|\x1b\\\\)|[@-_])").match(text, i)
                if not m:
                    self.pending = text[i:]
                    return
                seq = m.group(0)
                if seq.endswith("H") and seq.startswith("\x1b["):
                    parts = (seq[2:-1].split(";") + ["", ""])[:2]
                    self.row = max(int(parts[0] or 1) - 1, 0)
                    self.col = max(int(parts[1] or 1) - 1, 0)
                i = m.end()
                continue
            if c in "\r\n":
                i += 1
                continue
            if self.row < self.rows and self.col < self.cols:
                self.cells[self.row][self.col] = c
            wide = unicodedata.east_asian_width(c) in "WF"
            self.col += 2 if wide else (0 if unicodedata.combining(c) or c == "\u200d" else 1)
            i += 1

    def highest(self):
        found = [int(n) for row in self.cells for n in re.findall(r"POST-(\d+)-END", "".join(row))]
        return max(found, default=-1)


class Server(ThreadingHTTPServer):
    def handle_error(self, *args):
        pass  # the client quit before an answer it no longer needs


def run(bsky, delay, seconds):
    server = Server(("127.0.0.1", 0), handler(delay))
    threading.Thread(target=server.serve_forever, daemon=True).start()
    cfg = tempfile.mkdtemp()
    os.makedirs(f"{cfg}/accounts")
    with open(f"{cfg}/accounts/did_plc_me.json", "w") as f:
        json.dump({"service": f"http://127.0.0.1:{server.server_address[1]}", "did": "did:plc:me",
                   "handle": "me.test", "accessJwt": "a", "refreshJwt": "r"}, f)
    with open(f"{cfg}/accounts.json", "w") as f:
        f.write('{"current": "did:plc:me"}')
    pid, fd = pty.fork()
    if pid == 0:
        fcntl.ioctl(0, termios.TIOCSWINSZ, struct.pack("HHHH", 40, 120, 0, 0))
        os.environ.update(BSKY_CONFIG_DIR=cfg, BSKY_CACHE_DIR="off", TERM="xterm-256color")
        os.execv(bsky, [bsky])
    screen = Screen(40, 120)
    seen = b""
    highest = -1
    answered = False
    held_from = None
    next_key = 0.0
    start = time.monotonic()
    while True:
        now = time.monotonic()
        if held_from is None and now - start > 10:
            break  # the first post never came
        if held_from is not None and now - held_from >= seconds:
            break
        ready, _, _ = select.select([fd], [], [], 0.002)
        if ready:
            try:
                chunk = os.read(fd, 65536)
            except OSError:
                break
            seen = (seen + chunk)[-64:]
            screen.feed(chunk)
            highest = max(highest, screen.highest())
        if not answered and b"\x1b[5n" in seen:
            # A terminal without pictures: VT220 attributes, then "OK".
            os.write(fd, b"\x1b[?62;4c\x1b[0n")
            answered = True
        if held_from is None and highest >= 0:
            held_from = now
            next_key = now
        if held_from is not None and now >= next_key:
            os.write(fd, b"j")
            next_key += 1 / 30
    os.write(fd, b"q")
    time.sleep(0.2)
    try:
        os.kill(pid, 9)
    except ProcessLookupError:
        pass
    os.waitpid(pid, 0)
    server.shutdown()
    return highest


def main():
    bsky, delay, seconds = sys.argv[1], int(sys.argv[2]) / 1000, float(sys.argv[3])
    runs = int(sys.argv[4]) if len(sys.argv) > 4 else 5
    reached = [run(bsky, delay, seconds) for _ in range(runs)]
    print(json.dumps({"server_ms": int(delay * 1000), "seconds": seconds,
                      "reached": reached, "median": statistics.median(reached)}))


if __name__ == "__main__":
    main()
