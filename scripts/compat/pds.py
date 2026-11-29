#!/usr/bin/env python3
"""Provision disposable local identities and repository fixtures, then run atago."""
import json
import os
from pathlib import Path
import secrets
import subprocess
import sys
import time
import urllib.error
import urllib.request


def main():
    origin = os.environ['BSKY_SERVICE']
    if origin != 'http://127.0.0.1:13001':
        raise SystemExit('compat: only the disposable loopback PDS is permitted')
    # No redirects or ambient proxy settings can move bootstrap requests off loopback.
    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self, req, fp, code, msg, headers, newurl):
            return None

    opener = urllib.request.build_opener(urllib.request.ProxyHandler({}), NoRedirect())

    def request(path, body=None, token=None, timeout=10):
        headers = {'Content-Type': 'application/json'}
        if token:
            headers['Authorization'] = 'Bearer ' + token
        req = urllib.request.Request(origin + path, data=None if body is None else json.dumps(body).encode(), headers=headers)
        with opener.open(req, timeout=timeout) as response:
            return json.load(response)

    for attempt in range(60):
        try:
            version = request('/xrpc/_health', timeout=1)
            break
        except (OSError, ValueError):
            if attempt == 59:
                raise SystemExit('compat: local PDS did not become ready')
            time.sleep(1)
    report = Path(os.environ.get('BSKY_COMPAT_REPORT_DIR', 'target/compat/pds')).resolve()
    report.mkdir(parents=True, exist_ok=True)
    (report / 'pds-server.json').write_text(json.dumps(version, indent=2) + '\n')
    password = secrets.token_urlsafe(24)
    alice = request('/xrpc/com.atproto.server.createAccount', {
        'handle': 'alice.test', 'email': 'alice@example.test', 'password': password,
    })
    request('/xrpc/com.atproto.server.createAccount', {
        'handle': 'bob.test', 'email': 'bob@example.test', 'password': secrets.token_urlsafe(24),
    })
    token, did = alice['accessJwt'], alice['did']
    app = request('/xrpc/com.atproto.server.createAppPassword', {'name': 'compat'}, token)
    # Login precedes every selection, including heavy jobs that omit login scenarios.
    subprocess.run(['bsky', '--json', 'login', 'alice.test', '--password-stdin'],
                   input=password + '\n', text=True, check=True, stdout=subprocess.DEVNULL)
    def put(collection, rkey, record):
        return request('/xrpc/com.atproto.repo.putRecord', {
            'repo': did, 'collection': collection, 'rkey': rkey, 'record': record,
        }, token)
    put('app.bsky.actor.profile', 'self', {'$type': 'app.bsky.actor.profile',
        'displayName': 'Compat Alice', 'description': 'Disposable local account'})
    root = put('app.bsky.feed.post', '000-root', {'$type': 'app.bsky.feed.post',
        'text': 'compat root', 'createdAt': '2026-01-01T00:00:00Z'})
    count = 105 if os.environ.get('COMPAT_GROUP') not in ('core', 'usable') else 0
    for i in range(count):
        put('app.bsky.feed.post', f'000-page{i:03}', {'$type': 'app.bsky.feed.post',
            'text': f'page {i:03} 漢字 e\u0301', 'createdAt': '2026-01-01T00:00:00Z'})
    # Probe only the local endpoint. Unexpected auth/server errors fail provisioning.
    search = False
    try:
        request('/xrpc/app.bsky.actor.searchActors?q=alice', token=token)
        search = True
    except urllib.error.HTTPError as error:
        body = json.load(error)
        print("Local account search capability:", error.code, body, flush=True)
        if error.code != 400 or body.get('error') != 'InvalidRequest' or body.get('message') != 'No service configured for /':
            raise
    env = dict(os.environ, BSKY_COMPAT_DID=did,
               BSKY_COMPAT_TOKEN=token, BSKY_COMPAT_PASSWORD=password,
               BSKY_COMPAT_APP_PASSWORD=app['password'], BSKY_COMPAT_ROOT_URI=root['uri'],
               BSKY_COMPAT_ROOT_CID=root['cid'], BSKY_NO_APPVIEW='1')
    env.pop('BSKY_HAS_ACCOUNT_SEARCH', None)
    if search:
        env['BSKY_HAS_ACCOUNT_SEARCH'] = '1'
    spec = Path(__file__).resolve().parents[2] / 'crates/bluesky-terminal-client/e2e/compat'
    with (report / 'pds.json').open('w') as output:
        result = subprocess.run(['atago', 'run', '--ci', '--parallel', '1', '--report', 'json',
                                 *sys.argv[1:], str(spec)], env=env, stdout=output)
    print((report / 'pds.json').read_text())
    return result.returncode


if __name__ == '__main__':
    raise SystemExit(main())
