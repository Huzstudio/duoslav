#!/bin/sh
# Restores only into an ephemeral, dedicated restore service. Never targets the primary db service.
set -eu
test "$#" -eq 1 || { echo 'Usage: scripts/restore-check.sh backups/file.dump' >&2; exit 2; }
test -f "$1"
docker compose --profile restore up -d --wait restore-db
# No --clean or volume removal. A reused nonempty target fails safely.
docker compose exec -T restore-db pg_restore --exit-on-error --no-owner --no-acl -U restorecheck -d duoslav_restorecheck < "$1"
docker compose exec -T restore-db psql -v ON_ERROR_STOP=1 -U restorecheck -d duoslav_restorecheck -c 'SELECT count(*) AS lessons FROM current_lessons; SELECT count(*) AS attempts FROM answers;'
printf 'Restore verified in isolated tmpfs service. Stop it with: docker compose --profile restore stop restore-db\n'
