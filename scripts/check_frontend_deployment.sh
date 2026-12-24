#!/bin/sh
# Check this repository's frontend and API in a disposable Compose project.
set -eu
cd "$(dirname "$0")/.."
work=$(mktemp -d)
project="duoslav-smoke-${GITHUB_RUN_ID:-local}-$$"
export DUOSLAV_FRONTEND_IMAGE=duoslav-frontend:ci
compose() {
  docker compose -p "$project" --env-file deploy/turnstile-e2e.env.example \
    -f compose.yaml -f deploy/compose.turnstile-e2e.yaml --profile web "$@"
}
cleanup() { compose stop >/dev/null 2>&1 || true; rm -rf "$work"; }
trap cleanup EXIT
docker build -t "$DUOSLAV_FRONTEND_IMAGE" frontend
compose up -d --no-build --wait db backend frontend caddy
compose run --rm --no-deps backend import-content
compose run --rm --no-deps backend import-expansion
curl --fail --silent http://localhost:3330/healthz > "$work/health.json"
curl --fail --silent http://localhost:3330/login > "$work/login.html"
curl --fail --silent http://localhost:3330/api/v1/curriculum > "$work/curriculum.json"
status=$(curl --silent --output "$work/auth.json" --write-out '%{http_code}' http://localhost:3330/api/v1/auth/me)
test "$status" = 401
python3 - "$work" <<'PY'
import json,pathlib,sys
p=pathlib.Path(sys.argv[1])
assert json.loads((p/'health.json').read_text())['status']=='ok'
assert 'Duoslav' in (p/'login.html').read_text()
assert len(json.loads((p/'curriculum.json').read_text())['lessons'])==335
assert json.loads((p/'auth.json').read_text())['error']['code']=='authentication_required'
print('PASS: Duoslav frontend, Caddy API routing, curriculum and authenticated endpoint protection')
PY
