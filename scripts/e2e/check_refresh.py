"""Separate explicit refresh requests from the Nostr background subscription."""
import json
import sys
from pathlib import Path

client, phase = sys.argv[1:]
messages = [
    json.loads(line)
    for line in Path('requests.jsonl').read_text(encoding='utf-8').splitlines()
]
if client == 'nstr':
    requests = [
        m for m in messages
        if m[0] == 'REQ' and m[1] != 'new-posts'
        and any(1 in f.get('kinds', []) and 'until' not in f for f in m[2:])
    ]
else:
    path = {
        'bsky': '/xrpc/app.bsky.feed.getTimeline',
        'msky': '/api/notes/timeline',
        'mstdn': '/api/v1/timelines/home',
    }[client]
    requests = [m for m in messages if m['path'].split('?')[0] == path]
if phase == 'before':
    Path('reads-before.txt').write_text(str(len(requests)))
    Path('refresh-now').touch()
else:
    before = int(Path('reads-before.txt').read_text())
    assert len(requests) > before, (before, requests)
    if client != 'nstr':
        assert any(m['refresh'] for m in requests[before:]), requests
    print('R refetched the timeline')
