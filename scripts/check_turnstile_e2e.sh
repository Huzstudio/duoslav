#!/bin/sh
# Test the current frontend and backend with official keys in a disposable stack.
set -eu
fixture_source=$(mktemp -d)
project="duoslav-turnstile-e2e-${GITHUB_RUN_ID:-$(date +%s)}"
compose() { docker compose -p "$project" --env-file deploy/turnstile-e2e.env.example -f compose.yaml -f deploy/compose.turnstile-e2e.yaml --profile web "$@"; }
cleanup() { compose --profile restore stop >/dev/null 2>&1 || true; rm -rf "$fixture_source"; }
trap cleanup EXIT
export DUOSLAV_BACKEND_IMAGE=duoslav-backend:turnstile-e2e
export DUOSLAV_FRONTEND_IMAGE=duoslav-frontend:turnstile-e2e
docker build -t "$DUOSLAV_BACKEND_IMAGE" -f backend/Dockerfile .
docker build --build-arg NEXT_PUBLIC_TURNSTILE_SITE_KEY=1x00000000000000000000AA -t "$DUOSLAV_FRONTEND_IMAGE" frontend
compose up -d --no-build --wait db backend frontend caddy
compose run --rm --no-deps backend import-content
compose run --rm --no-deps backend import-expansion --dry-run
compose run --rm --no-deps backend import-expansion
compose run --rm --no-deps backend import-expansion --dry-run
compose run --rm --no-deps backend seed-test-audio-fixture
# Browser dependencies live outside both owned worktrees.
npm install --prefix "$fixture_source/browser-runner" --no-audit --no-fund --package-lock=false playwright@1.64.1
NODE_PATH="$fixture_source/browser-runner/node_modules" node scripts/e2e/turnstile-ui.cjs
# Verify additive migrations, persistence and an isolated restore of this exact test stack.
compose restart db
compose up -d --no-build --wait db
compose restart backend
compose up -d --no-build --wait backend
curl --fail --silent http://localhost:3330/api/v1/health/ready >/dev/null
compose exec -T db sh -c 'exec pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --format=custom --no-owner --no-acl' > "$fixture_source/database.dump"
compose --profile restore up -d --wait restore-db
compose exec -T restore-db pg_restore --exit-on-error --no-owner --no-acl -U restorecheck -d duoslav_restorecheck < "$fixture_source/database.dump"
restored=$(compose exec -T restore-db psql -At -v ON_ERROR_STOP=1 -U restorecheck -d duoslav_restorecheck -c 'SELECT count(*) FROM current_lessons; SELECT count(*) FROM users; SELECT count(*) FROM _sqlx_migrations;')
migration_count=$(find backend/migrations -name '*.sql' | wc -l | tr -d ' ')
test "$restored" = "335
2
$migration_count"
printf 'PASS: database/backend restart, all migrations, backup and isolated restore of 335 lessons and two browser-registered users.\n'
printf 'Test project %s stopped with its disposable database volume retained. No images were published.\n' "$project"
