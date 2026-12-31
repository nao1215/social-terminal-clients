"""Check the state models in models/ and keep the traces the clients replay.

Each model is simulated with a fixed seed. Every step is checked against the
model's invariant, and the traces are written to <name>.json in
terminal-kit's test support, which the clients' tests replay into their App. --check fails when that file is not
what the model gives now. --verify also runs Apalache's bounded model checker,
which needs Java and takes minutes, so the nightly workflow runs it.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
MODELS = ROOT / 'models'
# Where the traces go: terminal-kit's test support, which the clients' tests
# take as a dev-dependency, so a published crate's tests still find them.
TRACES_DIR = ROOT / 'crates/terminal-kit/src/test_support'
TOOLCHAIN = 'quint 0.35.0'
TRACES = 128
STEPS = 16
SEED = '0x1'
# Apalache checks every state this many steps deep; 8 takes about 8 minutes.
VERIFY_STEPS = 8


def plain(value):
    """An ITF value as plain JSON: ints, sorted lists for sets and tuples."""
    if isinstance(value, dict):
        if '#bigint' in value:
            return int(value['#bigint'])
        if '#set' in value:
            return sorted((plain(x) for x in value['#set']), key=json.dumps)
        if '#tup' in value:
            return [plain(x) for x in value['#tup']]
        return {k: plain(v) for k, v in value.items() if k != '#meta'}
    if isinstance(value, list):
        return [plain(x) for x in value]
    return value


def steps(states):
    """What a replay needs of each state, which is the step taken into it,
    how many answers the spinner counts after it, the targets the screen
    shows as written and those the account shown is writing to, which a
    client may show as written from the press."""
    return [{'name': s['last']['name'], 'target': s['last']['target'], 'id': s['last']['id'], 'pending': len(s['waited']), 'seen': s['seen'], 'held': sorted(t for a, t in s['claims'] if a == s['account'])} for s in states]


def situations(states):
    """The situations of the ledger a trace reaches."""
    seen = set()
    for before, after in zip(states, states[1:]):
        name, target, rid = after['last']['name'], after['last']['target'], after['last']['id']
        seen.add(name)
        if name == 'write' and [o for o in before['claims'] if o[1] == target]:
            seen.add('write while another account writes there')
        if name == 'writeRefused' and any(r['kind']['tag'] == 'Write' and r['target'] == target and r['account'] == before['account'] and r['epoch'] < before['epoch'] for r in before['out']):
            seen.add('write refused for an account used again')
        if name == 'switch' and any(r['kind']['tag'] == 'Write' for r in before['out']):
            seen.add('switch with a write on its way')
        if name == 'answer':
            r = next(r for r in before['out'] if r['id'] == rid)
            if r['epoch'] < before['epoch']:
                seen.add('answer to an account no longer shown')
                if r['kind']['tag'] == 'Write' and r['account'] == before['account']:
                    seen.add('write answered after switching away and back')
            if r['id'] in before['adopted']:
                seen.add('answer to a thread opened while read ahead')
            if r['kind']['tag'] == 'Ahead' and r['epoch'] < before['epoch'] and any(o['kind']['tag'] == 'Ahead' and o['target'] == r['target'] and o['epoch'] == before['epoch'] for o in before['out']):
                seen.add('old read-ahead answered while the account shown reads the same thread')
                if any(o['kind']['tag'] == 'Ahead' and o['target'] == r['target'] and o['epoch'] == before['epoch'] and o['id'] in before['adopted'] for o in before['out']):
                    seen.add('old read-ahead answered while the account shown waits for the same thread')
    return seen


WANTED = {'reload', 'write', 'writeRefused', 'readAhead', 'open', 'switch', 'answer',
          'write while another account writes there', 'write refused for an account used again',
          'answer to an account no longer shown', 'answer to a thread opened while read ahead',
          'switch with a write on its way', 'write answered after switching away and back', 'old read-ahead answered while the account shown reads the same thread',
          'old read-ahead answered while the account shown waits for the same thread'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='fail when a saved trace file is stale')
    parser.add_argument('--verify', action='store_true', help='also run the bounded model checker')
    args = parser.parse_args()
    quint = os.environ.get('QUINT', str(MODELS / 'node_modules/.bin/quint'))
    for source in sorted(MODELS.glob('*.qnt')):
        if args.verify:
            subprocess.run([quint, 'verify', str(source), '--invariant=invariant', '--max-steps=' + str(VERIFY_STEPS)], check=True)
        with tempfile.TemporaryDirectory() as directory:
            subprocess.run([quint, 'run', str(source), '--backend=typescript', '--invariant=invariant', '--max-steps=' + str(STEPS), '--max-samples=' + str(TRACES), '--n-traces=' + str(TRACES), '--seed=' + SEED, '--out-itf=' + directory + '/trace{seq}.itf.json'], check=True, stdout=subprocess.DEVNULL)
            paths = sorted(Path(directory).glob('*.itf.json'), key=lambda p: int(p.name[len('trace'):-len('.itf.json')]))
            runs = [[plain(state) for state in json.loads(p.read_text())['states']] for p in paths]
        if len(runs) != TRACES:
            raise RuntimeError('expected ' + str(TRACES) + ' traces, got ' + str(len(runs)))
        missing = WANTED - set().union(*(situations(r) for r in runs))
        if missing:
            raise RuntimeError(source.name + ' traces miss: ' + ', '.join(sorted(missing)))
        result = {'toolchain': TOOLCHAIN, 'source_sha256': hashlib.sha256(source.read_bytes()).hexdigest(), 'traces': [steps(r) for r in runs]}
        rendered = json.dumps(result, sort_keys=True, separators=(',', ':')) + '\n'
        target = TRACES_DIR / (source.stem + '.json')
        if args.check:
            if not target.exists() or target.read_text() != rendered:
                raise RuntimeError(str(target.relative_to(ROOT)) + ' is stale: run python3 scripts/quint_models.py')
        else:
            target.write_text(rendered)
        print(source.name, len(runs), 'traces of', STEPS, 'steps', flush=True)


if __name__ == '__main__':
    main()
