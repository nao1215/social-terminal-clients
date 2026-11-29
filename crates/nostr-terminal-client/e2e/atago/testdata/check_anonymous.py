"""Public CLI reads need no account and contact only the local stand-in."""
import json
import os
from pathlib import Path
import subprocess

relay = Path('ready.txt').read_text(encoding='utf-8').strip()
config = json.loads(Path('cfg/config.json').read_text(encoding='utf-8'))
Path('cfg/config.json').unlink()
Path('cfg').rmdir()
os.environ['NSTR_CONFIG_DIR'] = str(Path('cfg').absolute())


def run(*args, ok=True):
    result = subprocess.run(['nstr', *args, '--json'], capture_output=True,
                            text=True, encoding='utf-8')
    assert (result.returncode == 0) == ok, (args, result.stdout, result.stderr)
    return result


found = run('search', '投稿', '--relay', relay)
posts = [json.loads(line) for line in found.stdout.splitlines()]
assert posts and '投稿' in posts[0]['text'], posts
for actor in [config['publicKey'], posts[0]['user']['username']]:
    author = run('author', actor, '--relay', relay)
    assert posts[0]['id'] in author.stdout, author.stdout
for command in ['note', 'thread', 'download']:
    result = run(command, posts[0]['id'], '--relay', relay)
    if command != 'download':
        assert posts[0]['id'] in result.stdout
pictures = run('search', 'local picture', '--relay', relay)
photo = json.loads(pictures.stdout.splitlines()[0])
Path('downloads').mkdir()
saved = run('download', photo['id'], '--relay', relay, '-o', 'downloads')
files = [json.loads(line) for line in saved.stdout.splitlines()]
assert files and all(Path(item['path']).read_bytes().startswith(b'\x89PNG') for item in files), files
for args in [('timeline',), ('notifications',), ('accounts',), ('like', posts[0]['id'])]:
    assert 'nstr login' in run(*args, ok=False).stderr
assert not Path('cfg/config.json').exists()
# An explicit account typo or malformed configuration must not silently fall back.
assert 'cannot open config' in run('author', config['publicKey'], '--account', 'missing', '--relay', relay, ok=False).stderr
Path('cfg').mkdir()
Path('cfg/config.json').write_text('{', encoding='utf-8')
assert 'cannot parse config' in run('search', '投稿', '--relay', relay, ok=False).stderr
# The override replaces saved searchRelays too: the dead port must never be used.
config['relays'] = config['searchRelays'] = ['ws://127.0.0.1:1/']
Path('cfg/config.json').write_text(json.dumps(config), encoding='utf-8')
assert posts[0]['id'] in run('search', '投稿', '--relay', relay).stdout
