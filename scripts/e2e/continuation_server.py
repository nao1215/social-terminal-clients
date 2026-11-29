"""Local HTTP stand-in with cursor-dependent pages and a request journal."""
import http.server
import json
from pathlib import Path
import sys
from urllib.parse import parse_qs, urlsplit

client = sys.argv[1]


class Handler(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        path = urlsplit(self.path)
        query = parse_qs(path.query)
        with Path('requests.jsonl').open('a') as stream:
            stream.write(json.dumps({'path': path.path, 'query': query}) + '\n')
        start = int(query.get('cursor' if client == 'bsky' else 'max_id', ['0'])[0])
        limit = int(query.get('limit', ['20'])[0])
        rows = []
        for i in range(start, min(4, start + limit)):
            name = 'bot' if i == 0 else 'alice'
            if client == 'bsky':
                row = {'uri': f'at://did:plc:{name}/app.bsky.feed.post/p{i}', 'cid': f'c{i}', 'author': {'did': f'did:plc:{name}', 'handle': f'{name}.test', 'viewer': {'following': 'yes'}}, 'record': {'text': f'entry {i}', 'createdAt': '2026-11-30T00:00:00Z'}}
                if i == 1:
                    row['embed'] = {'$type': 'app.bsky.embed.images#view', 'images': [{'thumb': 't', 'fullsize': 'f', 'alt': ''}]}
                if i == 2:
                    row['embed'] = {'$type': 'app.bsky.embed.video#view', 'cid': 'video', 'playlist': 'local'}
                if not path.path.endswith('searchPosts'):
                    row = {'post': row}
            else:
                row = {'id': str(i + 1), 'account': {'id': name, 'username': name, 'acct': name}, 'content': f'<p>entry {i}</p>', 'created_at': '2026-11-30T00:00:00Z'}
            rows.append(row)
        end = start + len(rows)
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        if client == 'bsky':
            body = {'posts' if path.path.endswith('searchPosts') else 'feed': rows}
            if end < 4:
                body['cursor'] = str(end)
        else:
            body = rows
            self.send_header('Link', f'<http://127.0.0.1:{self.server.server_port}{path.path}?max_id={end}>; rel="next"' if end < 4 else '<http://127.0.0.1/previous>; rel="prev"')
        self.end_headers()
        self.wfile.write(json.dumps(body).encode())

    def log_message(self, *args):
        pass


server = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler)
url = f'http://127.0.0.1:{server.server_port}'
Path('cfg/accounts').mkdir(parents=True)
if client == 'bsky':
    Path('cfg/accounts/did_plc_me.json').write_text(json.dumps({'service': url, 'did': 'did:plc:me', 'handle': 'me.test', 'accessJwt': 'acc', 'refreshJwt': 'ref'}))
Path('ready.txt').write_text(url)
server.serve_forever()
