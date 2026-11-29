#!/usr/bin/env bash
# Official PDS and PLC, with no AppView, relay or external identity service.
set -euo pipefail
ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
umask 077
work="$(mktemp -d "${TMPDIR:-/tmp}/stc-pds.XXXXXXXX")"
export DOCKER_CONFIG="$work/docker"
mkdir "$DOCKER_CONFIG"
name="$(basename "$work" | tr '[:upper:].' '[:lower:]-')"
pds='ghcr.io/bluesky-social/pds:0.4.55@sha256:9b049925dbbe3988addd51b3499dd105cef588325b0afbcc3c0d27e037fc0562'
plc='ghcr.io/bluesky-social/did-method-plc:plc-f2ab7516bac5bc0f3f86842fa94e996bd1b3815b@sha256:c78a4e972c356610851078757f1ebe4f359634c24909209d740c1dbe74395b83'
cleanup() {
    result=$?
    if [[ "$result" != 0 ]]; then
        docker logs --tail 40 "$name" >&2 2>/dev/null || true
    fi
    docker rm -fv "$name-proxy" "$name" "$name-plc" >/dev/null 2>&1 || true
    docker network rm "$name" "$name-edge" >/dev/null 2>&1 || true
    rm -rf -- "$work"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
docker pull "$pds" >/dev/null
docker pull "$plc" >/dev/null
docker network create --internal "$name" >/dev/null
# PLC's upstream in-memory database is sufficient for disposable identities.
docker run -d --name "$name-plc" --network "$name" --network-alias plc \
    --dns 127.0.0.1 -e PORT=2582 "$plc" node ../dist/bin.js >/dev/null
python3 - "$work" <<'PY'
from pathlib import Path
import secrets
import sys
Path(sys.argv[1], 'pds.env').write_text('\n'.join([
    'PDS_JWT_SECRET=' + secrets.token_hex(32),
    'PDS_ADMIN_PASSWORD=' + secrets.token_hex(24),
    'PDS_PLC_ROTATION_KEY_K256_PRIVATE_KEY_HEX=' + secrets.token_hex(32),
]) + '\n')
PY
docker run -d --name "$name" --network "$name" --dns 127.0.0.1 \
    --mount type=volume,destination=/pds --env-file "$work/pds.env" \
    -e PDS_HOSTNAME=pds.test -e PDS_PORT=3000 -e PDS_DEV_MODE=true \
    -e PDS_DATA_DIRECTORY=/pds -e PDS_BLOBSTORE_DISK_LOCATION=/pds/blobs \
    -e PDS_DID_PLC_URL=http://plc:2582 -e PDS_SERVICE_HANDLE_DOMAINS=.test \
    -e PDS_INVITE_REQUIRED=false -e PDS_RATE_LIMITS_ENABLED=false \
    -e PDS_CRAWLERS= -e PDS_HANDLE_BACKUP_NAMESERVERS= \
    -e PDS_BSKY_APP_VIEW_URL= -e PDS_BSKY_APP_VIEW_DID= "$pds" >/dev/null
# Only the fixed-upstream proxy has an edge network; PDS and PLC cannot egress.
docker network create "$name-edge" >/dev/null
cat > "$work/nginx.conf" <<EOF
events {}
http {
  access_log off;
  server {
    listen 3000;
    client_max_body_size 16m;
    location / {
      proxy_pass http://$name:3000;
      proxy_set_header Host \$http_host;
    }
  }
}
EOF
docker create --name "$name-proxy" --network "$name-edge" \
    -p 127.0.0.1:13001:3000 -v "$work/nginx.conf:/etc/nginx/nginx.conf:ro" \
    nginx:1.28.0-alpine@sha256:30f1c0d78e0ad60901648be663a710bdadf19e4c10ac6782c235200619158284 >/dev/null
docker network connect "$name" "$name-proxy"
docker start "$name-proxy" >/dev/null
export BSKY_SERVICE=http://127.0.0.1:13001
export BSKY_CONFIG_DIR="$work/config"
export BSKY_COMPAT_ROOT="$ROOT"
export LANG=C.UTF-8 LC_ALL=C.UTF-8 NO_PROXY=127.0.0.1 no_proxy=127.0.0.1
unset HTTP_PROXY HTTPS_PROXY ALL_PROXY http_proxy https_proxy all_proxy
cd "$ROOT"
cargo build --profile e2e --locked -p bluesky-terminal-client
export PATH="$ROOT/target/e2e:$PATH"
python3 "$ROOT/scripts/compat/pds.py" "$@"
