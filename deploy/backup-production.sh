#!/bin/sh
# Local backup only; encryption/off-server replication require a configured destination.
set -eu
umask 077
: "${DUOSLAV_SERVER_ROOT:?Set DUOSLAV_SERVER_ROOT to the verified installed release tree}"
backup_root="$DUOSLAV_SERVER_ROOT/backups"
mkdir -p "$backup_root"
backup_file="$backup_root/duoslav-$(date -u +%Y%m%dT%H%M%SZ).dump"
test ! -e "$backup_file"
"$DUOSLAV_SERVER_ROOT/current/scripts/production-compose.sh" exec -T db sh -c 'exec pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --format=custom --no-owner --no-acl' > "$backup_file.tmp"
mv "$backup_file.tmp" "$backup_file"
sha256sum "$backup_file" > "$backup_file.sha256"
printf 'Local database backup completed: %s\n' "$backup_file"
