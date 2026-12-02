"""Local Misskey stand-in that pages users/notes by untilId, with a request journal.

Usage: note_pages_server.py <notes> <name>

The account `me` has <notes> notes, n0001 the oldest. users/notes answers
the newest `limit` notes older than `untilId`; the first page asked with an
untilId starts with the note untilId names again, so the client sees a note
twice across pages. Each request is appended to <name>-requests.jsonl, and
the server's URL is written to <name>-ready.txt and its port to
<name>-port.txt once it listens.
"""
import http.server
import json
from pathlib import Path
import sys

total = int(sys.argv[1])
name = sys.argv[2]

USER = {'id': 'u-me', 'username': 'me', 'host': None, 'name': '家族 👨‍👩‍👧 の私'}


def note(i):
    minutes = i
    return {
        'id': f'n{i:04d}',
        'createdAt': f'2026-11-{1 + minutes // 1440:02d}T{minutes % 1440 // 60:02d}:{minutes % 60:02d}:00.000Z',
        'userId': 'u-me',
        'user': USER,
        'text': f'ノート {i} 🐈‍⬛',
    }


# Newest first, as Misskey lists them.
NOTES = [note(i) for i in range(total, 0, -1)]
repeated = False


class Handler(http.server.BaseHTTPRequestHandler):
    def do_POST(self):
        global repeated
        length = int(self.headers.get('Content-Length', '0'))
        body = json.loads(self.rfile.read(length) or b'{}')
        with Path(f'{name}-requests.jsonl').open('a', encoding='utf-8', newline='\n') as stream:
            stream.write(json.dumps({'path': self.path, 'limit': body.get('limit'), 'untilId': body.get('untilId')}) + '\n')
        if self.path == '/api/users/show':
            answer = USER
        elif self.path == '/api/users/notes':
            limit = int(body.get('limit', 10))
            until = body.get('untilId')
            if until is None:
                answer = NOTES[:limit]
            else:
                at = next((k for k, n in enumerate(NOTES) if n['id'] == until), len(NOTES))
                older = NOTES[at + 1:]
                if not repeated and at < len(NOTES):
                    repeated = True
                    answer = [NOTES[at]] + older[:limit - 1]
                else:
                    answer = older[:limit]
        else:
            self.send_response(404)
            self.end_headers()
            return
        data = json.dumps(answer).encode()
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.send_header('Content-Length', str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
Path(f'{name}-port.txt').write_text(str(server.server_port))
Path(f'{name}-ready.txt').write_text(f'http://127.0.0.1:{server.server_port}')
server.serve_forever()
