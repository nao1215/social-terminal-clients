"""Put Apalache where Quint looks for it, for `quint verify`.

Quint otherwise asks the unauthenticated GitHub releases API for it, which
shared CI runners hit the rate limit on, and unpacks it with the npm tar
package, which models/package.json overrides to a major version Quint cannot
drive. A release download URL is not an API call, and the digest is fixed
here.

Usage: python3 scripts/install_apalache.py [QUINT_HOME]
"""
import hashlib
import os
from pathlib import Path
import shutil
import sys
import tarfile
import tempfile
import urllib.request

VERSION = '0.62.4'
URL = 'https://github.com/apalache-mc/apalache/releases/download/v' + VERSION + '/apalache.tgz'
DIGEST = '8ac8488422c30d552735bae11b92a2d014d8e02e8608702acc08f9a2d8a9abb2'
SOURCE = Path(__file__).resolve().parent.parent / 'models/node_modules/@informalsystems/quint/dist/src/apalache.js'


def check_version(source=SOURCE):
    """Fail when the Quint installed expects another Apalache."""
    if "DEFAULT_APALACHE_VERSION_TAG = '" + VERSION + "'" not in source.read_text(encoding='utf-8'):
        raise ValueError('Quint expects another Apalache; update VERSION and DIGEST in ' + Path(__file__).name)


def install(home):
    target = home / ('apalache-dist-' + VERSION)
    executable = target / 'apalache' / 'bin' / 'apalache-mc'
    if executable.exists():
        return executable
    home.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=home) as scratch:
        archive = Path(scratch) / 'apalache.tgz'
        urllib.request.urlretrieve(URL, archive)
        with archive.open('rb') as stream:
            if hashlib.file_digest(stream, 'sha256').hexdigest() != DIGEST:
                raise ValueError('download checksum mismatch: apalache.tgz')
        unpacked = Path(scratch) / 'dist'
        with tarfile.open(archive) as bundle:
            bundle.extractall(unpacked, filter='data')
        if target.exists():
            shutil.rmtree(target)
        unpacked.rename(target)
    executable.chmod(0o755)
    return executable


def main():
    home = Path(sys.argv[1] if len(sys.argv) > 1 else os.environ.get('QUINT_HOME', Path.home() / '.quint'))
    check_version()
    print(install(home.resolve()))


if __name__ == '__main__':
    main()
