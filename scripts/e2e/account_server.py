#!/usr/bin/env python3
"""Disposable account login mock, bound only to IPv4 loopback."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
from pathlib import Path
from urllib.parse import parse_qs


class Handler(BaseHTTPRequestHandler):
    def log_message(self, *_args):
        pass

    def do_GET(self):
        self.answer()

    def do_POST(self):
        self.answer()

    def answer(self):
        raw = self.rfile.read(int(self.headers.get('Content-Length', 0))).decode()
        body = json.loads(raw) if raw.startswith('{') else parse_qs(raw)
        path = self.path.split('?')[0]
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
        data = json.dumps(result).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)


server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
Path('ready.txt').write_text('http://127.0.0.1:' + str(server.server_port))
server.serve_forever()
