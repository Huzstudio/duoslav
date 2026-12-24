#!/bin/sh
# Run from repository root. No source files, environment files or media are backed up here.
set -eu
umask 077
mkdir -p backups
backup_file="backups/duoslav-$(date -u +%Y%m%dT%H%M%SZ).dump"
test ! -e "$backup_file"
docker compose exec -T db sh -c 'exec pg_dump -U "$POSTGRES_USER" -d "$POSTGRES_DB" --format=custom --no-owner --no-acl' > "$backup_file.tmp"
mv "$backup_file.tmp" "$backup_file"
shasum -a 256 "$backup_file" > "$backup_file.sha256"
printf 'Created %s; encrypt and copy off-server using your configured backup service.\n' "$backup_file"
