"""Check the exact writes/filters recorded by the local relay; no network."""
import json
import sys
from pathlib import Path

# The relay writes requests.jsonl on its first message, so a client that quits
# before asking anything leaves no file: that is no writes, not a failure.
log = Path("requests.jsonl")
messages = [] if sys.argv[1] == "download-name" or not log.exists() else [json.loads(line) for line in log.read_text(encoding="utf-8").splitlines()]
writes = [message[1] for message in messages if message[0] == "EVENT"]
seed = json.loads(Path("seed.json").read_text(encoding="utf-8"))
parent = next(event for event in seed if event["content"] == "返信です")
root = next(event for event in seed if event["content"] == "はじめての投稿 🐈‍⬛")
alice = root["pubkey"]
repost_content = json.dumps({k: parent[k] for k in ("id", "pubkey", "created_at", "kind", "tags", "content", "sig")}, ensure_ascii=False, separators=(",", ":"))
mode = sys.argv[1]
if mode == "none":
    assert writes == [], writes
elif mode in ("delete", "contacts", "mute", "report", "quote"):
    assert len(writes) == 1, writes
    event = writes[0]
    assert event['pubkey'] == alice, event
    assert event['kind'] == {'delete': 5, 'contacts': 3, 'mute': 10000, 'report': 1984, 'quote': 1}[mode], event
    if mode == 'delete':
        assert ['e', root['id']] in event['tags'], event
    elif mode in ('contacts', 'mute'):
        target = parent['pubkey']
        old = next((e for e in seed if e['kind'] == event['kind'] and e['pubkey'] == alice), {'tags': []})
        before = {t[1] for t in old['tags'] if t[0] == 'p'}
        assert {t[1] for t in event['tags'] if t[0] == 'p'} == before ^ {target}, event
    elif mode == 'report':
        assert ['e', parent['id'], 'spam'] in event['tags'], event
        assert ['p', parent['pubkey'], 'spam'] in event['tags'], event
        assert event['content'] == 'fixture report', event
    else:
        assert any(t[0] == 'q' and t[1] == parent['id'] for t in event['tags']), event
        assert event['content'].startswith('quoted from tui'), event
elif mode == "download-name":
    note = next(e for e in seed if e['content'].startswith('local picture'))
    bits = bin(int(note['pubkey'], 16))[2:].zfill(256)
    charset = 'qpzry9x8gf2tvdw0s3jn54khce6mua7l'
    prefix = 'npub1' + ''.join(charset[int(bits[i:i+5], 2)] for i in range(0, 35, 5))
    print(prefix + '-' + note['id'][:12])
    sys.exit(0)
elif mode == "download":
    assert writes == [], writes
    pictures = list(Path('Downloads/nstr').glob('*'))
    assert pictures, pictures
    assert all(p.read_bytes().startswith(b'\x89PNG') for p in pictures), pictures
elif mode == "visitor":
    assert writes == [], writes
    filters = [f for message in messages if message[0] == "REQ" for f in message[2:]]
    assert any(f.get("search") == "carol" for f in filters), filters
    assert any(f.get("kinds") == [0] for f in filters), filters
    assert any(f.get("#e") for f in filters), filters
    assert all("" not in f.get("authors", []) for f in filters), filters
    assert all(not {3, 10000, 10050, 1059}.intersection(f.get("kinds", [])) for f in filters), filters
elif mode == "profile-chat":
    assert sorted(e['kind'] for e in writes) == [0, 1059, 1059], writes
    profile = next(e for e in writes if e['kind'] == 0)
    assert json.loads(profile['content'])['name'] == 'TUI profile'
    assert json.loads(profile['content'])['picture'] == 'http://127.0.0.1:9/alice.png'
    assert profile['tags'] == []
elif mode == "writes":
    assert len(writes) == 4, writes
    new = next(e for e in writes if e["kind"] == 1 and e["content"] == "new note\nsecond line")
    assert new["tags"] == [], new
    reply = next(e for e in writes if e["kind"] == 1 and e["content"] == "reply from tui")
    assert reply["tags"] == [["e", root["id"], "", "root"], ["e", parent["id"], "", "reply"]] + [["p", p] for p in sorted({alice, parent["pubkey"]})], reply
    reaction = next(e for e in writes if e["kind"] == 7)
    assert reaction["content"] == "+" and reaction["tags"] == [["e", parent["id"]], ["p", parent["pubkey"]], ["k", "1"]], reaction
    repost = next(e for e in writes if e["kind"] == 6)
    assert repost["tags"] == [["e", parent["id"], Path("ready.txt").read_text()], ["p", parent["pubkey"]]], repost
    assert repost["content"] == repost_content, repost
    assert all(e["pubkey"] == alice for e in writes), writes
elif mode == "reject":
    assert sorted(e["kind"] for e in writes) == [1, 6, 7], writes
    assert next(e for e in writes if e["kind"] == 1)["content"] == "keep this draft"
    for event in writes:
        if event["kind"] == 1:
            assert event["tags"] == []
        else:
            tags = [["e", parent["id"]], ["p", parent["pubkey"]]]
            if event["kind"] == 7:
                tags.append(["k", "1"])
                assert event["content"] == "+"
            else:
                tags[0].append(Path("ready.txt").read_text())
                assert event["content"] == repost_content
            assert event["tags"] == tags
elif mode == "pages":
    assert writes == []
    filters = [m[2] for m in messages if m[0] == "REQ" and 1 in m[2]["kinds"]]
    assert any(f.get("until") == 1767226600 and f["limit"] >= 40 for f in filters), filters
    assert any(parent["id"] in f.get("#e", []) for f in filters), filters
    assert any(f.get("ids") == [root["id"]] for f in filters), filters
else:
    raise AssertionError(mode)
print("checked " + mode)
