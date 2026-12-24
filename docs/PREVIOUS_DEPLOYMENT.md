# Historical Lingo deployment record

This record describes the upstream rollout history. Paths, hostnames, credentials policy and approvals below refer to that earlier deployment. Use [PRODUCTION.md](PRODUCTION.md) for the Duoslav repository cutover checklist.

# lingo.huzstudio.com deployment

This runbook supersedes historical deployment blockers in OPERATIONS.md. Publication is explicitly authorized by the user; it does not merge either development PR or modify main. Runtime images are assembled from immutable backend/frontend revisions outside worktrees. Never copy .assets, environment files or old user databases into a release.

## Isolation and TLS

Use `/opt/lingo-platform`, Compose project `lingo-platform`, its own default network and prefixed PostgreSQL/Caddy volumes. Existing `/opt/lingo` and english.huzstudio.com are a different legacy application and remain untouched. The host's other applications retain their ports, containers and networks. No production backend/PostgreSQL port is published. Only Caddy HTTPS is bound to loopback 13443.

Public ports 80/443 already belong to host Nginx. `deploy/nginx.lingo.conf` adds only the new hostname. Certbot webroot `/var/www/certbot` provisions/renews its public certificate. Nginx proxies via **verified HTTPS** to the dedicated Caddy gateway, trusting only that project's copied public local-CA root at `/etc/nginx/lingo-caddy-root.crt`; do not disable verification. Caddy retains API/frontend routing and security headers. Its persistent CA survives ordinary image replacement. If the CA volume changes, re-export the public root and validate/reload Nginx before switching traffic; never export its private keys.

## Releases and configuration

`/opt/lingo-platform/releases/<revision-pair>/` contains the archived source/config; `current` identifies the active release. `/opt/lingo-platform/shared/production.env` is mode 0600, outside source control, and contains only server configuration. Real production mode, HTTPS origin, strict hostname/action validation, provider-backed email and disabled test fixtures are mandatory. Public frontend Turnstile site key is a **build argument**; changing it requires a new image. Never print resolved Compose configuration, credentials, account tokens or database dumps.

```sh
sudo /opt/lingo-platform/current/scripts/production-compose.sh config --quiet
sudo /opt/lingo-platform/current/scripts/production-compose.sh up -d --no-build --wait db backend
sudo /opt/lingo-platform/current/scripts/production-compose.sh run --rm --no-deps backend import-content --dry-run
sudo /opt/lingo-platform/current/scripts/production-compose.sh run --rm --no-deps backend import-content
sudo /opt/lingo-platform/current/scripts/production-compose.sh up -d --no-build --wait worker frontend caddy
# Export ONLY /data/caddy/pki/authorities/local/root.crt from this project's Caddy.
# Install nginx.lingo.conf only after the public certificate and root CA exist.
sudo nginx -t && sudo systemctl reload nginx
curl --fail https://lingo.huzstudio.com/api/v1/health/ready
```

Before updating, preserve the current revision pair and image IDs, take a database backup and verify restore into a separate target. Keep compatible images; SQLx additive migrations alone do not make older binaries valid rollback candidates. Switch to the recorded compatible prior release if needed, never destructive down-migrations or production restore without authorization. First publication has no prior Lingo-platform application release; withdrawing only the new hostname is the availability rollback. Existing unrelated apps are not rollback targets.

## Backup, monitoring and providers

`deploy/lingo-platform-backup.service` and timer execute the project-scoped custom-format backup daily at 03:30 Europe/Istanbul (plus up to 15 minutes jitter) with restrictive permissions. Verify a backup with a fresh, unexposed tmpfs restore-db service and compare curriculum/migration counts; never restore over db. Local backups are **not** off-server disaster recovery. An encrypted external destination, retention policy and alert recipient remain separate setup requirements. This script never deletes backups or Docker volumes.

```sh
sudo /opt/lingo-platform/current/deploy/backup-production.sh
sudo /opt/lingo-platform/current/scripts/production-compose.sh --profile restore up -d --wait restore-db
# Feed one chosen dump to pg_restore --exit-on-error in restore-db, then stop only restore-db.
sudo /opt/lingo-platform/current/scripts/production-compose.sh ps
sudo systemctl status lingo-platform-backup.timer
```

Monitor public readiness, container health/restarts, disk space and pending/failed email/cleanup jobs; configure external uptime checks/alerts with an explicit destination. Keep private submissions out of proxy logs. Resend webhook HMAC verification is enabled and API acceptance is recorded separately from delivery events. Real Turnstile requires this exact hostname and each action; production test modes are forbidden. R2 must use distinct private buckets and exact-origin CORS before upload workflows are enabled. Without configuration these operations fail explicitly, never report success. Zero real curriculum audio mappings are verified, and no test-only fixture is enabled in production. Writing/pronunciation assessment and C2 expansion remain pending.

Actual publication results, image IDs, backup/restore and provider verification belong in STATUS.md, separately from this runbook.

## Executed public smoke check

From a trusted workstation with Python/uv:

```sh
uv run --with jsonschema python scripts/check_production.py
```

This uses normal certificate verification, checks frontend and API health, TR/RU schemas, 254 lessons, protected-route denial, absent test media and production rejection of Cloudflare's dummy token. It does not create an account, log in, send email or alter progress. The invalid-challenge requests must remain rejected. For actual registration, the user chooses their password and completes browser terms/verification; record server-side confirmation without exposing personal data. Treat actual object CRUD, browser CORS and privacy-domain settings as separate R2 checks.

## Prepared original-course update (not yet published)

Candidate runtime branches now add 75 original A1–C1 lessons, human writing feedback, guided lesson creation and mistake recommendations. This continuation does **not** update the existing live release. Keep both branch histories separate and use the exact runtime pair recorded in STATUS.md; do not merge main as a deployment shortcut.

Before a future authorized update, take a fresh production backup and verify isolated restore, record actual account/progress counts, and preserve the existing shared production.env. Migrations 0011/0012 only add writing/draft tables and a catalog-ID sequence. The old ten-migration backend is **not** a compatible rollback binary after those migrations: SQLx checks migration history. A compatible rollback may keep the new backend with the previous frontend, since existing contract routes remain available. Never run destructive down-migrations or restore over production as a routine rollback.

After starting the new backend, preview and apply only the separate original-course import:

```sh
sudo /opt/lingo-platform/current/scripts/production-compose.sh run --rm --no-deps backend import-expansion --dry-run
sudo /opt/lingo-platform/current/scripts/production-compose.sh run --rm --no-deps backend import-expansion
sudo /opt/lingo-platform/current/scripts/production-compose.sh run --rm --no-deps backend import-expansion --dry-run
# From the trusted workstation after publication:
uv run --with jsonschema python scripts/check_production.py --expect-expansion
```

Expect 75 additions on the first import and none on the second, unless the preview reports a protected editorial correction. Preserve all existing lesson hashes, sessions, account roles and progress. Test-only audio and synthetic admin/browser lessons must never be copied from disposable test databases to production. The runtime's strict Turnstile, Resend and private-R2 settings remain unchanged; new content still has no verified recorded audio or C2, and human feedback is not automatic writing/pronunciation scoring. New live feature verification is pending publication; the older provider verification in STATUS.md does not certify these new interfaces.

## Authorized multilingual release (2026-11-02)

The user explicitly requested completion followed by live deployment and commit/push. This supersedes the earlier candidate-only publication restriction above. Keep the two branch histories separate. The target remains SSH alias `huz-frontend`, `/opt/lingo-platform`, project `lingo-platform`; the legacy English app and all other host applications remain untouched.

Archive exact backend/frontend commits into a new release. `deploy/images.env` in that installed release contains only `LINGO_BACKEND_IMAGE` and `LINGO_FRONTEND_IMAGE` pins. The helper reads it after shared/production.env; do not edit or print shared provider credentials. Build Linux amd64 images locally. Native TTS requires no server inference runtime/model weights.

Install only the completed WAVs, manifest, coverage and NOTICE under `shared/study-audio/<version>/`, verifying SHA-256 after transfer. Select the installed pack with the `shared/study-audio/current` symlink. The helper enables the read-only audio override only when that pack's manifest exists; API recreation is required after changing the pointer. A running container resolves its mounted pack at creation. Preserve old packs until rollback no longer needs them. R2 publication is not claimed by this same-origin adapter release.

Before switching, take a fresh custom-format production backup and verify restore in the existing isolated tmpfs restore-db service. Rehearse migrations 0011–0014 and `rebuild-learning-state` there using the candidate-compatible backend. Compare aggregate fingerprints of users, lesson sessions, answers, completions, XP, reviews and all legacy lesson-version rows. Do not copy or print their raw data. Rebuild derives topic state from prior answers and does not rewrite XP or answer history.

The ten-migration backend is incompatible with the new fourteen-migration database. A prepared rollback release must use `lingo-backend:0dd8772-compatible-amd64` (all fourteen migrations, existing routes) with the previous frontend `lingo-frontend:20fda4c-amd64`. Preserve the old live release/images for reference, but never select its ten-migration backend after migration. Rollback switches compatible images/release pointers, never deletes volumes, reverses migrations or restores over production.

Apply only `import-expansion` after a preview confirms exactly 75 additions and zero protected editorial updates, then confirm a second preview is empty. Do not reimport or overwrite existing legacy lesson versions. Run `rebuild-learning-state` once after migration, then compare the same aggregate fingerprints again. Run the ordinary public security smoke with `--expect-expansion` and `check_study_completion.py` against a current-database read-only export; require all 329 lessons' TR/RU native texts/audio bindings and normal/slow WAV samples. Authenticated UI verification belongs in a disposable local database; never seed a production user/session or enable test fixtures.
