# Target Architecture

This document describes the new application's target architecture; it does not claim a working setup already exists.

## Components

| Layer | Choice | Responsibility |
| --- | --- | --- |
| Frontend | Next.js, TypeScript, Tailwind | Interface, accessibility, interactions, locally pending operations |
| API | Rust, Axum, Tokio | Identity, content access, assessment, progress, authorization |
| Data | PostgreSQL, SQLx | Persistence, transactions, migrations, job queue |
| Media | Cloudflare R2 | Images, lesson audio, permitted learner recordings |
| Bot protection | Cloudflare Turnstile | Challenge tokens validated by the Rust backend |
| Email | Resend | Transactional account and security messages |
| Network | Caddy | HTTPS and same-origin routing |
| Operations | Docker Compose | Single-server services, volumes, health checks, resource limits |

Browser → Caddy → Next.js; `/api/v1/*` → Rust → PostgreSQL. The backend communicates with R2 for authorized media operations. PostgreSQL is not exposed to the internet. Next.js server code must not duplicate backend business rules. The legacy static Next.js + SQLite architecture is not automatically the target architecture.

## Suggested code layout

`frontend/`, `backend/`, `contracts/`, `scripts/`, `deploy/`, and `docs/`. Keep `.assets/` as source material. Update README once the actual structure exists. Organize Rust into auth, users, curriculum, lessons, assessment, progress, review, media, and admin modules.

## Data model

Users, sessions, preferences, and roles; levels, modules, lessons, content versions, questions, answer variants, translations, and media; lesson sessions, answer attempts, completions, and vocabulary reviews; XP ledger entries, daily goals, and achievements; content reports and background jobs.

Assessment is associated with question type and content version. Repeating a lesson is a valid new attempt; retrying the same network request is not. Unique operation identifiers and database constraints must preserve this distinction.

## API and synchronization

Use REST under `/api/v1`, an OpenAPI contract, consistent error bodies, and request identifiers. Do not include answer keys in initial question payloads. Return correctness, accepted answers, and relevant explanations through controlled assessment responses.

Persist pending answers in a local queue and retry when connectivity returns. Include operation identifiers and content versions. Conflicts must not silently lose data. Calculate daily streaks using the learner's time zone; document how time zone changes affect them. Full offline lesson packages are a separate development stage.

## Security

Apply secure password hashing, HttpOnly/Secure cookies, CSRF protection, session revocation, and rate limits. Keep Google/Apple and password-reset provider configuration on the server. Check roles and resource ownership in every relevant API. Never log passwords, tokens, or raw audio recordings.

Do not expose R2 secret keys to the frontend. Signed uploads must be short-lived and associated with the user; verify file size, type, and the uploaded object. Use separate access policies for public lesson media and private learner recordings. Limit CORS to required origins and methods.

## Turnstile and Resend integrations

Require Turnstile for registration, password login, password-reset requests, and verification-email resend requests. The frontend obtains a token; Rust validates it through Siteverify before applying the protected action. Reject missing, invalid, expired, or reused tokens; verify expected hostname and action. Handle provider failures with a retryable response rather than bypassing protection. Reset the widget when a fresh token is needed and preserve form input. Turnstile complements rate limiting and CSRF protection. Use official test keys only in development/test environments. See [Cloudflare server-side validation](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/).

Send transactional email through Resend from the Rust backend/worker. Use Turkish/Russian HTML and plain-text templates for verification, password resets, and required account/security notices. Persist jobs and delivery state; combine application-level duplicate prevention with provider idempotency keys for retries. API acceptance does not prove delivery. Verify webhook signatures and deduplicate events before updating delivery state. Keep recovery responses neutral about account existence, and use expiring single-use tokens stored as hashes. See [Resend idempotency](https://resend.com/docs/dashboard/emails/idempotency-keys).

Planned configuration names: `NEXT_PUBLIC_TURNSTILE_SITE_KEY` (public), `TURNSTILE_SECRET_KEY`, `TURNSTILE_EXPECTED_HOSTNAME`, `RESEND_API_KEY`, `RESEND_FROM_EMAIL`, `RESEND_WEBHOOK_SECRET`, and `APP_BASE_URL`. Except for the site key, these belong in server configuration. No real values are included here. Sender-domain verification, DNS setup, allowed Turnstile hostnames, and real delivery checks remain deployment prerequisites; selecting providers does not mean those steps are complete.

## Operations and performance

Prepare multi-stage Docker builds, a persistent PostgreSQL volume, health checks, restart policies, and resource limits. Initially use a PostgreSQL job queue and Rust worker for background processing. Apply suitable cache headers to media; never place private user API responses in shared caches.

CPU/RAM budgets and concurrent-user targets are not yet defined. Propose targets using measurements during initial setup; do not promise unverified capacity. Load-test reports must include environment, data volume, concurrency, error rate, and latency percentiles.

Back up the database automatically to storage outside the server. Test restoration in an isolated environment. Treat image rollback separately from database migration rollback; verify compatibility between the previous release and current schema. Add a secret-free `.env.example` and actual setup commands during implementation.
