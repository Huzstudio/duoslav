#!/bin/sh
# Production frontend image; explicit local-only backend test settings. No deployment.
set -eu
cd "$(dirname "$0")/.."
root=$(mktemp -d)
export DUOSLAV_E2E_COMPOSE_PROJECT="duoslav-frontend-e2e-$(date +%s)"
export DUOSLAV_E2E_BACKEND_ROOT="$root"
export DUOSLAV_BACKEND_IMAGE=duoslav-backend:frontend-e2e
export DUOSLAV_FRONTEND_IMAGE=duoslav-frontend:frontend-e2e
compose() { docker compose -p "$DUOSLAV_E2E_COMPOSE_PROJECT" --env-file "$root/deploy/turnstile-e2e.env.example" -f "$root/compose.yaml" -f "$root/deploy/compose.turnstile-e2e.yaml" -f "$root/database-port.yaml" --profile web "$@"; }
cleanup() { compose stop >/dev/null 2>&1 || true; rm -rf "$root"; }
trap cleanup EXIT
cp -R ../backend ../deploy ../compose.yaml ../.dockerignore "$root/"
cat > "$root/database-port.yaml" <<'YAML'
services:
  db:
    ports: ['127.0.0.1:55434:5432']
  backend:
    healthcheck:
      interval: 2s
      retries: 15
YAML
docker build -t "$DUOSLAV_BACKEND_IMAGE" -f "$root/backend/Dockerfile" "$root"
docker build --build-arg NEXT_PUBLIC_TURNSTILE_SITE_KEY=1x00000000000000000000AA -t "$DUOSLAV_FRONTEND_IMAGE" .
compose up -d --no-build --wait db backend frontend caddy
compose run --rm --no-deps backend import-content
compose run --rm --no-deps backend import-expansion
compose run --rm --no-deps backend seed-test-audio-fixture
export DUOSLAV_E2E_BASE_URL=http://localhost:3330
export DUOSLAV_E2E_DATABASE_URL=postgres://duoslav:local-e2e-only-password@127.0.0.1:55434/duoslav_turnstile_test
export DUOSLAV_E2E_OFFICIAL_TESTS=true
npm run e2e -- "$@"
printf 'Production-image e2e complete. Test services stop on exit; database volume retained.\n'
