# Backend setup and operations

## Local native verification

Install Rust stable, PostgreSQL 17 and Python 3. Create an empty `lingo_dev` database with a dedicated local role, then follow README backend commands. Tests require `TEST_DATABASE_URL` ending in `_test`; they create separate schemas and never clear an existing database. No production login bypass or mock provider success is included.

## Compose

```sh
cp .env.example .env
# Set POSTGRES_PASSWORD. Use URL-safe characters in the password for DATABASE_URL interpolation.
docker compose config --quiet
docker compose up -d --build --wait db backend
docker compose run --rm backend import-content --dry-run
docker compose run --rm backend import-content
docker compose up -d worker
curl --fail http://127.0.0.1:8080/api/v1/health/ready
```

Database access is internal only. The API binds a development port on loopback. The worker requires real Resend configuration to deliver; it retains queued work when configuration is absent. Never use development Turnstile test keys in production. Missing Turnstile configuration fails closed rather than simulating success.

Full website deployment additionally requires the frontend branch to supply `frontend/Dockerfile` with a server listening on `0.0.0.0:3000`. Backend ownership deliberately does not create a replacement. Until this exists and integration is verified, do not describe the full website as deployable. Native development also needs a frontend-owned same-origin `/api/v1` proxy from Next.js on port 3000 to Rust on port 8080; that proxy has not been verified here.

```sh
# After reviewing frontend integration, domain/DNS, TLS, credentials and release image tags:
docker compose --profile web up -d --build --wait
```

Set APP_ENV=production, APP_BASE_URL=https://your-domain, DOMAIN, real Turnstile expected hostname/keys, and verified Resend sender/key/webhook secret. Use immutable release tags/digests in LINGO_BACKEND_IMAGE and LINGO_FRONTEND_IMAGE; record the previous tags before deployment. Base images currently use maintained major tags; pin reviewed digests in release configuration before production. Never publish `.env`, resolved Compose configuration or database dumps.

Caddy routes `/api/v1/*` to Rust and all other traffic to Next.js. Same-origin API mutations require exact APP_BASE_URL Origin. Authenticated mutations also require X-CSRF-Token. The backend emits structured request ID/status/latency logs without URLs, credentials, request/response bodies or user submissions. Health readiness checks PostgreSQL only; provider configuration/delivery are separate release checks.

## Provider setup

Turnstile actions are `register`, `login`, `password_reset`, `verification_resend`. The backend checks Siteverify success, hostname and action. Set the widget action accordingly. Official test keys may be used only in development with actual Siteverify requests; they are not an offline bypass. Production rejects documented test secrets. Verify hostname/action mismatch, expiry, reuse and network failure in staging with actual configured keys.

Resend uses `POST /emails`, a persistent job UUID as Idempotency-Key, and at most five attempts within the verification/reset token lifetime. Jobs marked `accepted` only mean API acceptance. Configure the webhook endpoint `/api/v1/webhooks/resend` with RESEND_WEBHOOK_SECRET. Raw-body HMAC verification requires Svix headers and a five-minute timestamp window; duplicate event IDs are checked against their payload hash. Delivery events are recorded separately. Actual sending, domain DNS, bounce/delivery processing and crash recovery still need provider-backed staging verification.

Account email links place tokens in a URL fragment. Frontend must read the fragment and POST to `/auth/verify` or `/auth/password-reset/consume`; never add tokens to query strings or analytics. Tokens expire after 30 minutes, are stored as hashes and consumed transactionally. Reset revokes every account session.

R2 media manifests contain checksums and deterministic object keys; no source or personal data has been uploaded. The backend now offers owner-scoped quarantine upload tickets and validates bytes before conditional ETag copy to a separate verified key. Set R2_ACCOUNT_ID, R2_ACCESS_KEY_ID, R2_SECRET_ACCESS_KEY, R2_BUCKET and a distinct R2_PRIVATE_BUCKET; both buckets must initially be private, and private recordings must never use a public custom domain. Configure exact-origin bucket CORS for PUT with Content-Type and Content-Length; configure one-day expiry for the quarantine prefix. Finalized objects are fetched only through owner-authorized short-lived GET URLs. A DELETE route removes owned objects; automatic recording retention jobs remain pending. Local signing/validation/ownership checks do not prove actual R2 behavior; full PUT/GET/copy/delete/CORS staging checks remain required. Public lesson media and private recordings need separate access policies; media mapping and review must precede upload. Pronunciation scoring is not implemented.

References: [Resend send API](https://resend.com/docs/api-reference/emails/send-email), [Resend webhook verification](https://resend.com/docs/webhooks/verify-webhooks-requests), [Svix manual verification](https://docs.svix.com/receiving/verifying-payloads/how-manual), [R2 presigned URLs](https://developers.cloudflare.com/r2/api/s3/presigned-urls/).

## Backup and isolated restore

```sh
scripts/backup.sh
scripts/restore-check.sh backups/lingo-TIMESTAMP.dump
```

Backups use custom-format pg_dump, restrictive permissions and SHA-256 sidecars. They contain private learner data: encrypt and copy off-server with a separately configured backup destination and retention policy. The script does not pretend that local output is an off-server backup. Suggested schedule after destination setup: daily, retaining 7 daily and 4 weekly snapshots; run isolated restore monthly. Scheduling/off-server storage remain pending.

Restore-check only targets `restore-db`, an unexposed tmpfs service. It refuses to clean or overwrite a nonempty database. No script deletes volumes. Backend Compose startup, PostgreSQL/backend restart persistence, backup creation and isolated restore passed in Linux CI at commit `4fe086b` (run https://github.com/berkayhuz/lingo/actions/runs/41304675347). The local Docker daemon remains unavailable; full frontend/Caddy and production restore drills are still pending.

## Release and rollback

Run Python parity tests, Rust tests with disposable PostgreSQL, format/Clippy, contract validation, Compose validation and container build before publishing images. CI is configured for these checks; local results are recorded in STATUS.md. CI success must be checked on GitHub rather than inferred from configuration.

Migrations are additive and SQLx tracks checksums. The deployed database role currently runs migrations at startup; separate migration and runtime privileges are a production hardening follow-up. Before deploying, back up and restore to an isolated target, then verify the previous image against the new schema. Image rollback is switching to the previous immutable image tag; it does not reverse migrations. Never run destructive down-migrations or restore over production without separate authorization.

## Monitoring and capacity

Monitor readiness failures, HTTP 5xx/latency, process/container restarts, PostgreSQL connection/storage pressure, pending/failed email jobs and expired worker leases. `SELECT status,count(*) FROM email_jobs GROUP BY status` is a basic queue check. Alert routing and external uptime monitoring need deployment access and are pending.

Initial evaluation target: 20 concurrent learners, <1% errors and p95 under 300 ms for ordinary curriculum/lesson/progress reads on a measured single-server environment. This is a proposed target, not verified production capacity. Provider calls and password hashing have separate latency budgets. Load-test reports must identify hardware, build mode, data size, concurrency, sample count, errors and latency percentiles; do not extrapolate local read-only measurements into production capacity.

Lesson operation UUIDs cache the exact original response per account. Media upload ticket UUIDs have a separate namespace: retries keep the upload ID but re-sign a pending URL, while changed payloads or already finalized/deleted ticket reuse conflict. Keep operation IDs stable per queued request and generate new UUIDs for distinct operations.

## Integration sessions and account cleanup

Contract 0.3.0 adds `/onboarding/complete`, `/profile`, persisted presentation preferences, `/placement/sessions`, `/review/sessions`, `/vocabulary` and `/vocabulary/sessions`, with owned `/practice-sessions/{id}` answer/completion routes. Practice snapshots survive content changes; practice awards zero XP and does not complete lessons. Placement is diagnostic only. See INTEGRATION_CHECKLIST.md for frontend mapping requirements.

The existing worker also processes `account_cleanup` even when Resend is unconfigured. Account deletion revokes access and removes private learner state immediately. Outstanding R2 keys remain in a durable cleanup task, scheduled six minutes later so existing upload URLs expire. The worker retries failures every five minutes; inspect `SELECT count(*),max(attempts) FROM account_cleanup` and alert on overdue tasks. Do not clear this queue to simulate provider deletion. Final account removal waits for actual object deletes. Published shared content retains nullable audit references; backups require separate encrypted retention/deletion handling.

The combined CI smoke script archives frontend revision `509de072927c36e944d628bb6a6c5d4916d30073` to a disposable external directory and builds its unedited Dockerfile. It uses HTTP loopback Caddy for routing verification; this does not verify production HTTPS/DNS or provider-authenticated UI flows. The local Docker daemon is still unavailable, so actual container evidence must come from the observed Linux run.

Migration rollback caution: the prior six-migration binary uses SQLx's default strict migration inventory and can reject a database containing migrations 0007–0010. Additive SQL does not by itself make that old binary a valid rollback image. Keep the current compatible image, preserve backups and rehearse a specific forward-compatible release pair before production; do not delete SQLx history or run destructive down-migrations to force an old image to start. This continuation has not deployed either version.

Observed combined deployment blocker: [Linux run 41307546015](https://github.com/berkayhuz/lingo/actions/runs/41307546015) passed backend migration/restart/backup/restore but the unchanged frontend image failed at `npm ci`: TypeScript 6.0.3 versus openapi-typescript 7.13.0's peer ^5.x. Caddy/full-web startup was not reached. Fix the dependency/lockfile in the frontend-owned branch; do not bypass peer validation or describe the full web deployment as verified. After the frontend fix, update the exact revision in the smoke script and rerun.

## Authorized domain publication

For the Duoslav cutover checklist, use [PRODUCTION.md](PRODUCTION.md). Its explicit project helper and HTTPS host-edge override supersede the historical local-Docker/npm blockers above. Do not run the generic default-project commands against the shared server; existing legacy Lingo and unrelated applications are separate deployments.
