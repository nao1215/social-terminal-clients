#!/usr/bin/env python3
"""Disposable account login mock, bound only to IPv4 loopback."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import socketserver
import json
from pathlib import Path
from urllib.parse import parse_qs
import argparse
import sys
import time
import threading

# Windows emulates append mode with a seek before each write, so two handler
# threads can overwrite each other's line; one writer at a time keeps every request.
LOG_LOCK = threading.Lock()


def mark(stage):
    # Printed only so a readiness timeout shows how far startup got.
    print(f"{time.monotonic():.3f} {stage}", file=sys.stderr, flush=True)


mark("started")

parser = argparse.ArgumentParser()
parser.add_argument("--arrivals", choices=["bsky", "msky", "mstdn"])
args = parser.parse_args()



class LoopbackServer(ThreadingHTTPServer):
    """Skip HTTPServer's reverse lookup of the bound address.

    HTTPServer.server_bind resolves 127.0.0.1 with socket.getfqdn, which can
    stall on macOS runners; a loopback mock never needs the name.
    """

    def server_bind(self):
        socketserver.TCPServer.server_bind(self)
        host, port = self.server_address[:2]
        self.server_name, self.server_port = host, port

class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        self.answer()

    def do_POST(self):
        self.answer()

    def arrivals(self, path, body):
        home = path in ('/api/v1/timelines/home', '/api/notes/timeline', '/xrpc/app.bsky.feed.getTimeline')
        if home:
            self.server.reads += 1
            # Pagination does not release the arrival before the initial draw.
            older = body.get('untilId') or 'max_id=' in self.path or 'cursor=' in self.path
            if older:
                return {'feed': []} if args.arrivals == 'bsky' else []
            ids = [3, 2, 1] if Path("release-arrival").exists() else [2, 1]
            posts = []
            for i in ids:
                text = 'Arrival held until R' if i == 3 else ('Original timeline entry' if i == 2 else 'Older timeline entry')
                if i == 2 and Path('refresh-now').exists():
                    text = 'Refetched after R'
                stamp = f'2026-11-29T10:00:0{i}.000Z'
                if args.arrivals == 'bsky':
                    posts.append({'post': {'uri': f'at://did:plc:me/app.bsky.feed.post/{i}', 'cid': str(i), 'indexedAt': stamp, 'author': {'did': 'did:plc:me', 'handle': 'me.test'}, 'record': {'text': text, 'createdAt': stamp}}})
                elif args.arrivals == 'msky':
                    posts.append({'id': str(i), 'createdAt': stamp, 'user': {'id': 'me', 'username': 'me'}, 'text': text})
                else:
                    posts.append({'id': str(i), 'created_at': stamp, 'account': {'id': 'me', 'username': 'me', 'acct': 'me'}, 'content': '<p>' + text + '</p>'})
            return {'feed': posts} if args.arrivals == 'bsky' else posts
        if path.endswith('listNotifications'):
            return {'notifications': []}
        if 'notifications' in path or 'history' in path:
            return []
        if path.endswith('getUnreadCount'):
            return {'count': 0}
        if path.endswith('getPreferences'):
            return {'preferences': []}
        return {}

    def answer(self):
        raw = self.rfile.read(int(self.headers.get('Content-Length', 0))).decode()
        body = json.loads(raw) if raw.startswith('{') else parse_qs(raw)
        path = self.path.split('?')[0]
        if args.arrivals:
            with LOG_LOCK, open('requests.jsonl', 'a', encoding='utf-8') as log:
                log.write(json.dumps({'path': self.path, 'body': body, 'refresh': Path('refresh-now').exists()}) + '\n')
        if Path('fail-refresh').exists() and path == '/api/v1/timelines/home':
            self.send_error(503, 'fixture unavailable')
            return
        token = self.headers.get('Authorization', '').removeprefix('Bearer ') or body.get('i', '')
        name = token.removeprefix('fake-')
        account = {'id': name, 'username': name, 'acct': name}
        result = {}
        if path == '/api/v1/apps':
            result = {'client_id': 'mock-client', 'client_secret': 'mock-secret'}
        elif path == '/oauth/token':
            result = {'access_token': 'fake-' + body['code'][0], 'scope': 'read write'}
        elif path.startswith('/api/miauth/'):
            name = path.split('/')[3]
            result = {'ok': True, 'token': 'fake-' + name, 'user': {'id': name, 'username': name}}
        elif path in ('/api/v1/accounts/verify_credentials', '/api/i'):
            result = account
        elif path == '/api/v1/timelines/home':
            result = [{'id': '10', 'account': account, 'content': '<p>Timeline for ' + name + '</p>'}]
        elif path == '/api/notes/timeline':
            result = [{'id': '10', 'user': account, 'text': 'Timeline for ' + name}]
        elif path in ('/api/v1/notifications', '/api/i/notifications'):
            result = []
        elif path == '/api/meta':
            result = {'name': 'Mock Misskey', 'version': '2025.1.0'}
        if args.arrivals:
            result = self.arrivals(path, body)
        data = json.dumps(result).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)


mark("binding")
server = LoopbackServer(('127.0.0.1', 0), Handler)
mark("bound")
server.reads = 0
origin = 'http://127.0.0.1:' + str(server.server_port)
if args.arrivals:
    directory = Path('cfg/accounts')
    directory.mkdir(parents=True, exist_ok=True)
    if args.arrivals == 'bsky':
        account = {'service': origin, 'did': 'did:plc:me', 'handle': 'me.test', 'accessJwt': 'fake-access', 'refreshJwt': 'fake-refresh'}
        filename = 'did_plc_me.json'
    else:
        account = {'service': origin, 'userId': 'me', 'username': 'me', 'token': 'fake-me'}
        filename = '127.0.0.1_' + str(server.server_port) + '.json'
        Path('cfg/accounts.json').write_text(json.dumps({'current': '127.0.0.1:' + str(server.server_port)}))
    (directory / filename).write_text(json.dumps(account))
Path('ready.tmp').write_text(origin)
Path('ready.tmp').replace('ready.txt')
mark("ready")
def stop_when_requested():
    while not Path('stop-server').exists():
        time.sleep(0.05)
    server.shutdown()


if args.arrivals:
    threading.Thread(target=stop_when_requested, daemon=True).start()
server.serve_forever()
server.server_close()
Path('server-closed').touch()
# atago owns the lifetime of the service, even when its listener is closed.
threading.Event().wait()
