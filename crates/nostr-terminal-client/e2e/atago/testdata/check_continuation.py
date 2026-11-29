"""Verify disjoint CLI pages and author exclusion against relay.py only."""
import json
import os
from pathlib import Path
import subprocess
import sys
sys.path.insert(0, str(Path(__file__).parent))
from relay import BOB, public_of

os.environ['NSTR_CONFIG_DIR'] = str(Path('cfg').absolute())

def run(*args):
    result = subprocess.run(['nstr', *args, '--json'], text=True, encoding='utf-8', capture_output=True)
    assert result.returncode == 0, result.stderr
    values = [json.loads(line) for line in result.stdout.splitlines()]
    hints = [line for line in result.stderr.splitlines() if line.startswith('next: --cursor ')]
    return values, hints

first, hints = run('timeline', '-n', '2')
assert len(first) == 2 and len(hints) == 1, (first, hints)
second, hints2 = run('timeline', '-n', '2', '--cursor', hints[0].split()[-1])
assert len(second) == 2, (second, hints2)
if "--ties" not in sys.argv:
    assert not hints2, hints2
assert not ({v['id'] for v in first} & {v['id'] for v in second})
kept, hints = run('timeline', '-n', '1', '--exclude-author', public_of(BOB))
assert len(kept) == 1 and kept[0]['user']['id'] != public_of(BOB), kept
# A full page does not know whether more remains; the next one is empty.
if hints:
    more, hints = run('timeline', '-n', '1', '--exclude-author', public_of(BOB), '--cursor', hints[0].split()[-1])
    assert not more and not hints, (more, hints)

# These fixture events share a second: an until-only token would skip two.
if '--ties' in sys.argv:
    pages = []
    cursor = None
    for i in range(3):
        args = ['search', '#continuation', '-n', '1']
        if cursor:
            args += ['--cursor', cursor]
        values, hints = run(*args)
        assert len(values) == 1, values
        pages.extend(values)
        assert bool(hints) == (i < 2), hints
        cursor = hints[0].split()[-1] if hints else None
    assert len({v['id'] for v in pages}) == 3
    pub = first[0]['user']['username']
    kept, hints = run('search', '#continuation', '-n', '2', '--exclude-author', pub)
    assert not kept and not hints
    first_author, hints = run('author', public_of(BOB), '-n', '1')
    second_author, _ = run('author', public_of(BOB), '-n', '1', '--cursor', hints[0].split()[-1])
    assert first_author[0]['id'] != second_author[0]['id']
