# Turnstile development and e2e configuration

Rechecked November 1, 2026 against official [Cloudflare testing documentation](https://developers.cloudflare.com/turnstile/troubleshooting/testing/) and [Siteverify validation documentation](https://developers.cloudflare.com/turnstile/get-started/server-side-validation/). Real tokens expire after 300 seconds and are single-use; expired/reused tokens return `timeout-or-duplicate` and must not authenticate.

## Reproduction

Direct live Siteverify requests with Cloudflare's public dummy token `XXXX.DUMMY.TOKEN.XXXX` reproduced the frontend report:

| Public official secret | Observed response |
| --- | --- |
| `1x0000000000000000000000000000000AA` | success, hostname `example.com`, no action |
| `2x0000000000000000000000000000000AA` | failure, `invalid-input-response` |
| `3x0000000000000000000000000000000AA` | failure, `timeout-or-duplicate` |

Cloudflare's documentation illustrates a success response with `localhost` and an action, but its live test service returned the response above. The former backend correctly rejected that response under strict validation. Do not relax strict hostname/action checks globally to work around a test-provider response.

## Exact local setup

Use a disposable PostgreSQL database. For a frontend at `http://localhost:3300`:

```sh
export APP_ENV=test
export APP_BASE_URL=http://localhost:3300
export DATABASE_URL=postgres://lingo@127.0.0.1:55433/lingo_e2e_test
export TURNSTILE_MODE=official-test
export TURNSTILE_SECRET_KEY=1x0000000000000000000000000000000AA
export TURNSTILE_EXPECTED_HOSTNAME=example.com
export EMAIL_DELIVERY_MODE=outbox
# Do not set RESEND_API_KEY, RESEND_FROM_EMAIL or RESEND_WEBHOOK_SECRET in outbox mode.
cargo run --locked --manifest-path backend/Cargo.toml -- import-content
cargo run --locked --manifest-path backend/Cargo.toml
```

Set frontend `NEXT_PUBLIC_TURNSTILE_SITE_KEY=1x00000000000000000000AA` and `LINGO_API_PROXY=http://127.0.0.1:8080` for `next dev`. For the frontend's unchanged Dockerfile, bake the same public key with `--build-arg NEXT_PUBLIC_TURNSTILE_SITE_KEY=1x00000000000000000000AA`. Keep the backend APP_BASE_URL equal to the browser/Caddy origin, not the internal container URL. The test provider's expected hostname is **example.com**, not localhost. Widget actions remain `register`, `login`, `password_reset`, `verification_resend`.

`official-test` requires a documented official secret, exact dummy token, loopback APP_BASE_URL and the explicit provider hostname above. It still calls the fixed HTTPS Siteverify endpoint and requires `success=true`. Only the absent action is tolerated; a returned mismatched action is rejected. Failed/spent secrets never authenticate. The always-pass dummy token is reusable by design; use the spent secret to test the provider's duplicate failure. That behavior does not establish real-token expiry/replay verification in staging.

Outbox mode queues verification/reset emails without sending them. Registration returns `email_delivery: outbox_not_sent` and `email_verified: false`; Argon2 passwords, cookie sessions, Origin/CSRF and rate limits still apply. There is no runtime endpoint exposing email links or minting sessions. Existing e2e database helpers may inspect token/job state in the disposable database; production cannot use outbox mode. Starting a worker in outbox mode never contacts Resend. This permits actual API registration and password login without inventing email delivery or using database-seeded sessions.

## Production boundary

Defaults remain `TURNSTILE_MODE=strict`, `EMAIL_DELIVERY_MODE=resend`, `TEST_AUDIO_FIXTURE=false`. Production rejects every official test secret and every test-only setting. Strict mode requires both the configured hostname and the expected action after Siteverify success. Invalid APP_ENV/mode names, test keys without explicit mode, wrong test hostname, non-loopback test origins and mixed outbox/Resend credentials fail clearly at startup. Missing production provider settings also fail startup; missing optional development providers fail protected actions explicitly.

## Regression commands

```sh
cargo test --locked --manifest-path backend/Cargo.toml
TEST_DATABASE_URL=postgres://localhost/lingo_e2e_test cargo test --locked --manifest-path backend/Cargo.toml -- --include-ignored
```

The live test uses only public Cloudflare keys. It registers/logs in through actual handlers, verifies Argon2/cookies/local outbox persistence, and rejects missing/malformed tokens, failed Siteverify, wrong passwords and spent-token responses without seeding an account/session. Strict/production and configuration-error cases are unit-tested. Real customer-key verification and actual Resend delivery still require staging credentials.

## Isolated listening UI fixture

There are still **zero verified curriculum audio mappings**. To exercise the existing real lesson player and actual `/skip` endpoint without changing that fact:

```sh
# Requires APP_ENV=test, a loopback APP_BASE_URL and a database name ending in _test.
export TEST_AUDIO_FIXTURE=true
cargo run --locked --manifest-path backend/Cargo.toml -- seed-test-audio-fixture
```

Navigate an authenticated test browser to `/lesson/__test_listening__`. The fixture is an explicit `[TEST ONLY]` lesson with one `test` control answer and one synthetic 100 ms tone. Use the real “I cannot listen now” button. The fixture has no `current_lessons` pointer: it is absent from curriculum, vocabulary, placement and editor listings, and never imported/uploaded to R2. Its audio descriptor carries `test_only: true` and `provenance: synthetic_test_fixture`. The existing player's `status: verified` guard is used solely for the known generated WAV bytes, **not for curriculum speech verification**; every title/prompt marks it synthetic. Typed answers to the tone are rejected. The skip has no XP/correctness credit; the control also earns no XP, creates no review and never adds a curriculum completion. Turning the flag off hides fixture lesson/session/audio even if test database records remain. Production rejects the flag at startup.

This lets the unchanged frontend exercise the actual UI and skip endpoint; no response interception, fake answer score or claimed real listening integration is necessary. The live integration test covers byte serving, no curriculum publication, skip retry/zero credit/completion and disabled-fixture access denial. The original 179 dictations stay unverified with null URLs; the 171 writing activities stay review-only.

## Reproducible Docker/browser check

```sh
# Docker Compose >=2.24.4, Git, Node/npm and Chromium for Playwright 1.64.1:
npx --yes playwright@1.64.1 install chromium
scripts/check_turnstile_e2e.sh
```

The script uses `deploy/turnstile-e2e.env.example` and `deploy/compose.turnstile-e2e.yaml`: browser origin **http://localhost:3330**, loopback backend port 18082, dedicated `lingo_turnstile_test` database and unique Compose project. All credentials in that example are public official test keys or disposable local passwords. Do not use it as production configuration. It archives frontend PR #2 revision `1812f677efb96cfe7b9afafd7f97982f54a9c403` outside the worktree, builds the owner's unchanged Dockerfile with the public test site key, imports the real curriculum, and explicitly seeds only the synthetic fixture. No `frontend/` modifications or image publication occur.

At 1280×900 and 393×851 it completes the actual widget, registration form and password login form, then calls onboarding with the authenticated API before visiting the test lesson. The existing lesson UI sends actual answer/skip/completion requests. No response interception, seeded identities or authentication bypass is used. Checks assert outbox-not-sent/unverified email, zero fixture XP, unassessed listening and no fixture curriculum publication. The script then restarts PostgreSQL/backend and restores a custom-format backup into a separate tmpfs database, checking 254 lessons, two browser-registered users and ten migrations. Services stop on exit; Docker volumes are retained. CI installs Chromium with `--with-deps` and runs the same script. Internet access to Cloudflare and npm is required; failures are not silently skipped.

For frontend-owned e2e runs, use exactly these backend values and the same baked frontend site key, change the browser origin only to another loopback origin if needed, and keep `TURNSTILE_EXPECTED_HOSTNAME=example.com`. The fixture direct route is `/lesson/__test_listening__`; normal curriculum navigation intentionally never lists it. Real provider credentials are still required for production-key Turnstile checks, email delivery and R2 operations.
