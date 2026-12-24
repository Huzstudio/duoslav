# Duoslav handoff

## Live host migration preparation

- Scope covers `duoslav.com`, `duoslav.ru`, and their existing `www` redirects. The separate `test` environment remains on its current host.
- The active `lingo-platform` release uses PostgreSQL 17 and separate worker processes. Preserve its installed images, runtime settings, data volumes, current media manifests, and provider configuration for the host move.
- A PostgreSQL custom-format backup from the live database passed checksum verification and restored 51 public tables in an isolated PostgreSQL instance using the live database image. Take a fresh backup after write traffic and workers are quiesced for the final cutover.
- The destination has 4 GB of RAM and had about 870 MB available during the audit. Duoslav's live containers used about 600 MB at idle. The owner declined the capacity change and elected to keep Duoslav on the current host. The owner confirmed access to both Duoslav DNS zones for a future migration. The existing migration credential could not enumerate those zones.
- Production routes and data remain on the current server. Verify both live domains and their provider callbacks on the destination before changing DNS, then confirm the test routes still use the original host.

## Repository consolidation

- Frontend source: [`63ceb773`](https://github.com/berkayhuz/lingo/commit/63ceb77357632b706e79fc336dc9688177ddf8f3) from `agents/frontend`.
- Backend, shared API contract, and deployment templates: [`ee3e6cbd`](https://github.com/berkayhuz/lingo/commit/ee3e6cbd01e415b3d372ca7bd1ce738151557013) from `agents/backend`.
- The new private repository consolidates both source trees. The frontend generates types directly from `contracts/openapi.yaml`. The backend's 17 migration files and 24 committed content files match the backend source branch byte for byte.
- Duoslav is the displayed product, Rust binary, npm package and local Compose name. Existing browser storage, session cookie, outbound email idempotency identifiers and migration history remain compatible. The archived legacy corpus remains in the original private workspace.
- Both public sites and their read-only API readiness endpoints responded with HTTP 200 before the move. This source-only change has no deployment step. The exact installed revisions and production resource identities must be confirmed separately before any scheduled cutover.
- Local evidence: frontend lint, TypeScript and 62 unit tests passed. The Compose templates rendered, shell syntax checks passed, the OpenAPI validator checked 75 operations, and the expansion fixture check passed. Additional build and isolated database results are recorded separately as they complete.

### Consolidation verification

- The new repository's `main` branch contains both the frontend and backend. Its GitHub Actions jobs only verify source and disposable services.
- After the push, `duoslav.ru` and `duoslav.com` still returned HTTP 200 for the home page and API readiness endpoint. They retained the same CSS bundle as before the push and rendered Russian and Turkish respectively. No hosting, DNS, database or deployment changes were made.
- The original Next.js 16.4.3 production build reported a security advisory. The new source pins Next.js 16.5.3 and the matching ESLint configuration. This update has not been applied on the live server.
- The frontend workflow passed API type generation, lint, TypeScript, 62 tests and a Linux production build on Next.js 16.5.3. Component tests clear local storage after each case to isolate persisted choices.
- The native Rust formatter check passed on GitHub Actions. Known Clippy warnings in the imported backend are reported without preventing the integration checks. Backend integration verification uses disposable PostgreSQL.

### Earlier upstream evidence

The status entries below describe the original Lingo workstreams and previous deployments. Their revision and server references are historical.

## 2026-11-03 — activation guard caught deployment configuration issue

R2 publication completed and verified all 28,120 MP3 objects. The first activation returned to the compatible baseline after Docker rejected an unquoted flow-style tmpfs entry (`mode=1777` was parsed as a second mount). The source now quotes that single mount specification. The preflight fingerprint query also used an owner column absent from `answers`; its key now uses the actual session/question primary key, and psql is configured to fail on SQL errors. No production database restore or learner-data deletion occurred. The six C2 rows were imported additively and the writing backlog was zero. A separate network-isolated backup restore will validate the original progress snapshot before retrying activation.

## 2026-11-03 — production completion candidate

Implemented focused listening, all 179 original dictation mappings, 302 missing vocabulary examples, six C2 units, 14 dialogue missions, 69 irregular verbs, local Harper writing feedback (including a legacy-backfill command), bounded private Whisper transcription, offline lesson packages with idempotent server synchronization, opt-in deduplicated reminders and administrator publication without an independent-human gate. Google/Apple OAuth remains explicitly excluded.

Executed: 77 Rust unit tests; four disposable PostgreSQL suites; official Turnstile integration; 59 frontend tests, TypeScript and ESLint. The first broad Turnstile run exposed an empty-answer synthetic fixture being treated as gradeable after media projection; the answer boundary now checks actual source keys and verified course media, and the real integration passes. Existing A1–C1 source hashes remain unchanged.

Media audit: 335 course lessons, 4,529 primary English texts, 401 secondary dialogue texts, 9,860 English voice bindings, 9,128 required native bindings, 18,990 total catalogue bindings (including retained native entries), 28,120 verified MP3s, 916,389,206 audio bytes. No required text/audio binding is missing in the offline source audit. Local Whisper correctly transcribed a generated real English sentence in the Linux runtime.

Still required before the completion claim: browser/offline checks against the final real API, full R2 publication, migration-compatible rollback verification, backup/fingerprints, production activation and smoke, and authorized push. Runtime source is not yet live. See LOCAL_MEDIA.md and PRODUCTION_READINESS.md.

# Status and Handoff

Last updated: November 1, 2026, Europe/Istanbul.

## Latest handoff — original courses and integrated learning features

**Ready for the next model to take over.** User confirmed Opus would wait until this handoff. Work remained in isolated `agents/backend` and `agents/frontend` worktrees; main and `.assets/` are unchanged. The same agent handled the separately authorized frontend integration in its own branch. Historical phase/ownership/deployment statements below are retained as a timeline; this latest snapshot supersedes them.

- Runtime pair: backend **a8986ea**, frontend **58d7f0c**. Later commits only record verification or pin test infrastructure. PR #1/#2 remain open; neither was merged. This continuation did **not** publish the new package: the live site still runs the previously authorized backend 102c498 / frontend 20fda4c with 254 lessons.
- Authored **75 original bilingual A1–C1 lessons**, 15 per band, adding **825 activities**: 675 automatically assessed and 150 human-review writing/mediation tasks. Combined explicit imports produce **329 lessons / 4,810 activities**. Full source policy, counts and lesson IDs are in EXPANSION_REPORT.md. CEFR/British Council/Cambridge references inform original teaching; no publisher exercises/definitions/recordings were copied, and independent expert/translation review is still pending.
- Integrated source/dictionary links, readable contextual questions, unscored dialogue rehearsal, private writing/history with independent staff feedback, guided bilingual new-lesson drafts with independent admin publication, and owner-specific remaining-mistake recommendations. All persist through the actual API; server-side authorization, transactions, immutable retries and account-data cleanup are covered. Writing awards no XP, correctness, completion or certified level.
- Final production-Docker browser run against this runtime pair passed **43/43 in 3.6 minutes**, with no skipped tests: real UI registration/login, failed credentials, official-key Turnstile failure/retry, writing lost-response replay, human feedback, new-lesson publication, mistake focus, localized C1 reading, and synthetic listening skip/idempotency. Frontend typecheck/lint/format and 28 unit/component tests passed. See agents/frontend FRONTEND_STATUS.md for exact evidence.
- Backend: **21 unit tests**, all three disposable PostgreSQL/live Siteverify integration suites, **366 actual response schemas** (273 existing + 93 expansion), eight Python content tests, deterministic generation, OpenAPI, formatting and strict Clippy passed. Docker restart/schema checks and isolated tmpfs restore recovered **329 lessons / 4,810 activities / 12 migrations**. Separate browser/recovery data retained two API-registered users. No production sessions were manufactured.
- Final local Docker read measurement: 3,000 requests, 20 concurrent clients, zero errors, **41.96 ms p95**, with a revision-revalidated public catalog cache. Scope/raw measurements and limitations are in PERFORMANCE.md; this is not a production capacity guarantee.
- Linux CI **passed** at final delivery revision 0f0561b: https://github.com/berkayhuz/lingo/actions/runs/41328756373 . All verify steps succeeded, including Rust/PostgreSQL/live Siteverify, 366 schema responses, deterministic content checks, backend/frontend Docker builds, Compose migrations/restart/backup/isolated restore and official-key browser authentication/synthetic listening. Earlier 41328028747 was superseded and cancelled, not a failed runtime check.

### Remaining limits and next work

Real curriculum audio remains **zero verified mappings**: 179 dictations still require reviewed recordings/transcripts/segments. Only an explicitly isolated tone fixture proves the skip UI/API; it is excluded from production. Automatic writing/pronunciation scoring, C2, offline packages and a human screen-reader pass remain unavailable. Human content/translation review and actual staff feedback capacity remain necessary. R2 object CRUD/CORS, real production registration and Resend delivery were verified for the older live release; they do not certify a new frontend media-upload flow. Encrypted off-server backups/alert destinations remain pending.

Next: fetch both branches, inspect this section and frontend status, review original content and latest CI, then prepare any explicitly authorized paired publication using PRODUCTION.md. Preview/apply `import-expansion` separately; preserve all legacy IDs, progress and published corrections. Do not copy disposable test databases, enable fixture media in production, merge main or roll back to a ten-migration binary after applying migrations 0011/0012. Current code and documentation changes are committed before handoff; no other agent is concurrently editing them.

### Coverage by actual question type after both imports

| Type | Activities | Assessment |
| --- | ---: | --- |
| fill | 1,791 | Server automatic |
| mc | 906 | Server automatic |
| fix | 706 | Server automatic |
| tr | 305 | Server automatic |
| order | 265 | Server automatic |
| transform | 142 | Server automatic |
| ask | 92 | Server automatic |
| meaning | 54 | Server automatic |
| reply | 49 | Server automatic |
| write | 321 | Private human-review path; no automatic score |
| dict | 179 | Media-dependent; no verified curriculum audio |

### Reproduction commands used

```sh
python3 scripts/build_expansion.py --check
python3 -m unittest discover -s scripts/tests -v
cargo fmt --manifest-path backend/Cargo.toml -- --check
cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings
# Disposable PostgreSQL only; never production:
TEST_DATABASE_URL=postgres://macbook@127.0.0.1:55435/lingo_expansion_test TEST_API_TRACE_PATH=/tmp/lingo-integration-trace-final.json TEST_EXPANSION_TRACE_PATH=/tmp/lingo-expansion-trace.json cargo test --locked --manifest-path backend/Cargo.toml -- --include-ignored
uv run --with jsonschema python scripts/check_integration_trace.py /tmp/lingo-integration-trace-final.json
uv run --with jsonschema python scripts/check_integration_trace.py /tmp/lingo-expansion-trace.json
uv run --with openapi-spec-validator openapi-spec-validator contracts/openapi.yaml
scripts/check_turnstile_e2e.sh
# In the isolated frontend worktree's frontend/ directory:
npm run typecheck && npm run lint && npm test && npm run format:check
scripts/docker-e2e.sh
```

The task-owned native test cluster was temporary; start/configure a disposable PostgreSQL database before repeating native tests, or use the documented Docker runner. Test services stop with volumes retained. The source-to-course compiler is deterministic and never writes into .assets/.

## Workstream and delivery

Backend work is on `agents/backend` in the isolated `/Users/macbook/Desktop/Alexandra/lingo-backend` worktree. Draft PR: https://github.com/berkayhuz/lingo/pull/1. Logical changes are committed and pushed only to that branch. Main, `.assets/`, `frontend/` and `docs/FRONTEND_STATUS.md` have not been modified by this workstream. No merge, deployment, real email send or external media upload has occurred.

Frontend is owned separately on `agents/frontend`. No frontend feature or mobile/desktop integration is marked complete here. The backend branch references its agent-owned `frontend/Dockerfile` through the optional Compose web profile; full website integration remains unverified.

## Current integration continuation

PR #2 at `509de072927c36e944d628bb6a6c5d4916d30073` was inspected directly, including its handoff and actual HTTP adapter. The current contract is 0.3.0 with **46 operations** and **ten additive migrations**. New support covers explicit onboarding/profile/roles/preferences; placement, vocabulary and due-review sessions; version-bound issue reports and authorized administration lists/resolution; account deletion with durable media cleanup; listening skips and pinned resume payloads. Detailed endpoint/test/frontend-action mapping: [INTEGRATION_CHECKLIST.md](INTEGRATION_CHECKLIST.md).

Current local evidence: 17 Rust unit tests, the expanded PostgreSQL integration suite, **273 actual response schemas**, five Python migration tests, isolated source regeneration, strict Clippy/formatting and OpenAPI validation. Linux run https://github.com/berkayhuz/lingo/actions/runs/41307546015 at `a442d7f` passed every backend stage, including all ten migrations, response schemas, image build, restart and backup/restore. The overall run failed only when the unmodified frontend Dockerfile hit an npm peer conflict; Caddy/full-web smoke was not reached. The exact frontend blocker is recorded below. No production deployment or merge is authorized or performed.

Audio remains explicitly blocked: **zero semantically verified mappings/URLs** among 24 technically inspected MP3 tracks. The 179 dictations require human listening/transcript/segment review and provider-backed upload. The 171 writing activities remain writing review, not automatic scoring. Coverage for every question type is in [AUDIO_COVERAGE.md](AUDIO_COVERAGE.md). No missing audio is fabricated.

The frontend still needs contract regeneration, new capability flags and adapter mapping changes; infrastructure smoke checks do not prove its authenticated learner UI consumes these features. Real Turnstile, Resend and R2 checks remain credential-dependent. Practice earns no XP or lesson completion; placement recommendations are diagnostic only.

## Prior handoff scope (superseded where the continuation above adds support)


- Rust/Axum/Tokio/SQLx API, six additive PostgreSQL migrations, configuration validation, structured errors/request IDs/logs, liveness/readiness and a pinned Cargo lockfile.
- OpenAPI 3.1 contract with 29 operations, schemas, examples, error responses, cookie authentication, Origin/CSRF rules and operation identifiers. Initial contract was pushed before backend implementation; the same file has been expanded throughout.
- Argon2 passwords, opaque hashed cookie sessions, HttpOnly/SameSite and production Secure flags, session revocation, exact-Origin and CSRF enforcement, database-backed rate limits, hashed expiring single-use verification/reset tokens, and password-reset session revocation.
- Fail-closed Turnstile Siteverify adapter checking success/hostname/action. Missing provider configuration returns explicit failure; no production mock login or challenge bypass exists.
- PostgreSQL email jobs with leases, SKIP LOCKED claims, bounded retries, stable Resend idempotency keys, Turkish/Russian templates and token payload scrubbing. Raw-body Svix HMAC/timestamp validation, event-ID deduplication, delivery ordering and early-event reconciliation distinguish API acceptance from actual delivery.
- Curriculum in authored order, Turkish/Russian lesson/module queries, projected teaching material and initial questions without complete keys. Sessions pin immutable content version and locale. Assessment uses localized choices/keys; explanations arrive after assessment.
- Owner-scoped persistent answers/completion/progress. Transactions and per-account operation UUIDs handle concurrent retries, changed-input conflicts and XP once per answer. First correct earns 10 XP, repeated correct 2; 80% of all ready activities is the pass threshold. Writing/dictation blockers are explicitly excluded, so completion does not imply full-skill mastery.
- Regional spellings and context-restricted vocabulary variants, contractions, apostrophe omissions, numbers, accents, compounds, multi-blank reconstruction, targeted comma/contraction strictness and conservative typo guidance. Changes in negation, known words, numbers and short words are protected. Personal legacy overrides are not global keys.
- Persistent review intervals/due references, locale/timezone/goal/study-minute/English-variant preferences, study calendar and timezone-aware streaks with yesterday grace. Historical study dates are not rewritten after timezone changes.
- Editor correction drafts and a different administrator's publication review with audit notes; immutable active-session versions and safe reimport protection. Administrative review is not expert approval. No role-grant endpoint exists.
- R2 owner-scoped, size/MIME-bound quarantine upload URLs, byte/hash/magic verification, conditional ETag promotion, short-lived downloads and deletion. Lesson uploads require editor/admin; recordings require a separate private bucket. External R2 behavior is unverified.
- Non-root backend Docker image, PostgreSQL volume/internal network, worker, optional frontend/Caddy profile, resource limits, secret-free environment example, backup/isolated restore scripts and CI. Actual commands are in README and OPERATIONS.md.

## Source migration evidence

See [CONTENT_REPORT.md](CONTENT_REPORT.md) and `backend/content/` manifests.

| Level | Lessons | Questions |
| --- | ---: | ---: |
| Pre-A1 | 11 | 191 |
| A1 | 48 | 732 |
| A2 | 38 | 601 |
| B1 | 87 | 1,177 |
| B2 | 41 | 747 |
| C1 | 29 | 537 |
| Total | 254 | 3,985 |

- 83 frozen original lessons plus 171 authored lessons; generated copies are cross-checked rather than duplicated. Numeric lesson and `lesson-index` question IDs are preserved. Source prompts, types, answers, alternatives, explanations, choice sets, module placement and counts pass parity checks.
- All 11 legacy question types are retained. **3,635 questions are ready for automatic assessment; 179 need verified dictation media and 171 need writing review.** No fabricated writing/pronunciation scores.
- 14 branching dialogues and 69 irregular verbs are preserved as supplemental data; dedicated learner APIs/assessment for them remain pending. Dated personal scheduling is excluded. No old user progress/database/backup is imported.
- 24 MP3 files have hashes and deterministic R2 keys; transcripts, lesson mappings and actual upload are pending. Grammar DOCX XML yielded 319 fragments; topic mapping/editorial review is pending.
- Russian explanations have dictionary/generated entries, but that is not quality approval. 39 prompts contain Turkish-character residue requiring review. All translations remain labeled unreviewed.
- Source notices, lmscn attribution and Nunito OFL are retained and classified. The existing lmscn note records license-file uncertainty; distribution clearance remains pending.
- C2 has no source level or lessons. It remains an expansion target requiring content creation and human review.

## Executed verification

- Five Python tests passed: deterministic byte-identical conversion, lesson/question ID parity, private-path exclusion, supplemental counts, answer-overlay preservation and blocked activity states. Regeneration produced no unintended artifact drift.
- Seventeen Rust unit tests passed, including 56 source-derived assessment fixtures, every ready Turkish/Russian canonical alternative, requested apostrophe cases, targeted strictness, negative-meaning cases, timezone boundaries, key-free projections, official Svix vector/tampering/time window and R2 local signing/validation.
- Expanded PostgreSQL integration passed: repeated imports/preview, real lesson 83 completion, Russian meaning assessment, concurrent retries, changed-input conflict, ownership/CSRF/Origin denial, XP once, preference isolation, fresh-connection persistence, one-connection pool regression, media isolation, content correction publication/reimport/version pinning, token expiry/single-use/revocation and signed delivery deduplication/ordering.
- Rust formatting, strict Clippy, structural contract validation and full OpenAPI spec validation passed. Seven live loopback response shapes matched JSON Schema.
- Compose configuration and backup/restore shell syntax passed locally. Docker daemon is unavailable locally; Linux CI is used for container checks.
- Earlier GitHub runs passed the full Rust/PostgreSQL/Python checks and Linux image build, including https://github.com/berkayhuz/lingo/actions/runs/41299100100 at `0e9e83f`. Expanded run https://github.com/berkayhuz/lingo/actions/runs/41300634132 passed at `4a2a0dd`, including image build, backend Compose startup, content import, PostgreSQL/backend restart, live response checks, backup and isolated tmpfs restore. Run https://github.com/berkayhuz/lingo/actions/runs/41301609145 also passed at `99aa6e8`, including the regional-context fix and all container checks. The bounded editor-draft fix passed full Linux CI in run https://github.com/berkayhuz/lingo/actions/runs/41302364386 at `c86ee7f`. Full source regeneration also passed Linux CI in run https://github.com/berkayhuz/lingo/actions/runs/41303092543 at `312b8c9`. The final multilingual assessment source passed full Linux CI at `4fe086b`: https://github.com/berkayhuz/lingo/actions/runs/41304675347.
- Native custom-format content backup restored into a new isolated database with 254 lessons / 3,985 questions. A second native learner-state restore matched 2 synthetic users, 17 answers, 154 XP, 1 completion and 4 sessions. No existing database was overwritten.
- Final native release benchmark: 10,000 mixed public reads, concurrency 20, zero errors, p50 10.25 ms, p95 40.29 ms, p99 49.27 ms. This is loopback read evidence, not production capacity. Environment, comparisons and raw results are in [PERFORMANCE.md](PERFORMANCE.md).
- Verification correction retained for audit: the first contract count assertion expected 14 instead of 13 and failed before the shell continued to commit. Commit `63ee3b5` corrected the inaccurate initial commit-body claim; subsequent reference/count and full-spec checks passed. Locale work also caught/fixed an omitted SQL binding and an outdated interval test before commit.

## Actual commands

```sh
python3 scripts/verify_legacy_build.py             # isolated full source regeneration
python3 scripts/migrate_content.py                 # dry-run conversion parity
python3 scripts/migrate_content.py --write         # deterministic local artifacts
python3 -m unittest discover -s scripts/tests -v
cargo fmt --manifest-path backend/Cargo.toml -- --check
cargo clippy --locked --manifest-path backend/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path backend/Cargo.toml
TEST_DATABASE_URL=postgres://macbook@127.0.0.1:55432/lingo_backend_test cargo test --locked --manifest-path backend/Cargo.toml -- --include-ignored
DATABASE_URL=postgres://localhost/lingo_dev cargo run --manifest-path backend/Cargo.toml -- import-content --dry-run
DATABASE_URL=postgres://localhost/lingo_dev cargo run --manifest-path backend/Cargo.toml -- import-content
DATABASE_URL=postgres://localhost/lingo_dev cargo run --manifest-path backend/Cargo.toml
python3 scripts/validate_contract.py
uvx --from openapi-spec-validator openapi-spec-validator contracts/openapi.yaml
uv run --with jsonschema python scripts/check_api_contract.py
python3 scripts/load_test.py --base-url http://127.0.0.1:18080 --requests 10000
docker compose --env-file .env.example config --quiet
```

The executed database integration URL above points to the dedicated local test cluster, not production. Temporary native API/PostgreSQL test processes were stopped after verification; their data and dumps were retained. To resume the existing local test cluster: `/opt/homebrew/opt/postgresql@17/bin/pg_ctl -D /tmp/lingo-backend-pg -l /tmp/lingo-backend-pg.log -o "-h 127.0.0.1 -p 55432" start`. Portable setup/database creation and provider prerequisites are in README/OPERATIONS.md. Import preview initializes normal additive schema migrations first, then reports changes without modifying lesson rows. Tests use a fresh schema and require a database name ending in `_test`.

## Prior open dependencies (see current integration checklist for closed gaps)

- Frontend-generated types, session/locale/CSRF/operation-ID integration, token-fragment consumption, complete learner flows and visual/mobile/accessibility checks remain unverified. The web profile needs the frontend-owned Dockerfile on the integrated branch.
- Real Turnstile keys/hostnames, Resend sender DNS/API/webhook configuration and provider-backed registration/login/recovery/delivery/crash-recovery checks are pending. R2 account/bucket/CORS/access policies and real PUT/GET/copy/delete verification are pending. No provider success is fabricated.
- Full content publication is blocked on translation/content review, the 39 residue flags, 179 dictation activities, 171 writing activities, MP3/transcript/grammar mapping and source distribution review. Existing content is not expert-approved; C2 is unavailable.
- Dedicated review sessions, supplemental dialogue/verb learning APIs, placement/adaptive planning, prerequisite gating, badges/tasks, full offline packages/synchronization reconciliation and broader content creation remain future backend work. Checkpoints/tests currently use imported lesson/session assessment, not a separate placement engine.
- Google/Apple login, user export/deletion, recording retention automation, real speech/pronunciation services and broader account-security notifications remain pending.
- Authentication currently has a shared protective rate budget plus per-account login limits; trusted-proxy/per-client rate-limit tuning remains necessary before public traffic.
- Actual server specs, sustained authenticated load, production deployment, HTTPS/domain verification, off-server encrypted backup schedule/retention, real restore/release rollback rehearsal, image digest pinning, least-privilege runtime DB role and external alert routing are pending. No production data was reset and no Docker volumes were deleted.

## Next integration steps

1. Frontend owner resolves the PR #2 npm peer conflict (TypeScript 6.0.3 versus openapi-typescript 7.13.0 requiring ^5.x); then rerun the unchanged-image/Caddy smoke check against its reviewed revision.
2. Frontend agent regenerates contract types and maps server onboarding/profile/preferences, pinned sessions, practice/report/admin/delete/skip routes; then verify complete Turkish/Russian UI flows with configured providers.
3. Obtain human audio/transcript/segment and editorial review; verify actual Turnstile/Resend/R2 behavior in staging. No deployment or merge occurs here.

## Regional vocabulary correction

Unconditional regional vocabulary normalization could confuse nouns and verbs (for example `store data` versus `shop data`) or adjectives (`flat` versus `apartment`). Ambiguous variants now require narrow context, authored alternatives remain valid, and every regional dictionary word is protected from typo reinterpretation. New negative regressions and all existing fixtures/canonical sweeps pass. Fifteen unit tests, the PostgreSQL integration suite, formatting and strict Clippy passed locally. The regression initially exposed both an overbroad context window and a typo fallback; both were corrected before commit.

Inventory metadata follow-up: every source-manifest entry now has an explicit extension-derived file type, and all 24 MP3 media entries declare `audio/mpeg`. Five Python migration tests and deterministic regeneration passed; source files and runtime lesson payloads are unchanged.

## Editor payload boundary correction

The largest source lesson plus a valid correction rationale could exceed the learner JSON limit. Editor draft requests now have a bounded 256 KiB limit; general learner JSON remains 32 KiB. The integration suite posts real C1 lesson 251 with a long rationale and verifies success. It also caught and corrected rejection of source checkpoints with legitimately empty grammar-rule fields; existing nonempty rules still cannot be silently removed. Fifteen unit tests, expanded PostgreSQL integration, formatting, strict Clippy and full OpenAPI validation passed locally. Contract errors now include 413/default structured failures.

## Full source regeneration parity

`python3 scripts/verify_legacy_build.py` passed: the original curriculum compiler, run against an explicit educational/script allowlist in a disposable temporary directory, reproduced the curriculum and all 12 Turkish/Russian unit JSON files exactly. This independently verifies teaching metadata, examples, vocabulary, dialogue lines and translations as well as questions. Original sources were not written and no environment/database/backup files were copied. Added this check to CI; it requires Node.js in addition to Python and has passed locally.

## Apostrophe flexibility for uncontracted canonical answers

Extended bounded expected-side variants to accept `i dont know` for `I do not know`, `its cold` for `It is cold`, and `im ready` for `I am ready`, as well as the original contracted-canonical cases. Multiple omissions remain contextual; possessive `its`, missing negation and explicit spelling tasks remain protected. Auxiliary `has` uses preserved irregular participles rather than treating main-verb possession as an `is` contraction. Sixteen unit tests, the full PostgreSQL integration, strict Clippy, formatting, isolated source regeneration and five Python tests passed locally. No points are deducted for accepted omissions; canonical text is returned as guidance.

## Cyrillic normalization guard

Latin accent tolerance now removes only marks on Latin bases and recomposes preserved non-Latin letters before punctuation handling. Russian `мой`/`мои` and `всё`/`все` remain distinct, while `café`/`cafe` and `Kadıköy`/`Kadikoy` still match. Conservative typo tolerance is restricted to English letters so UTF-8 byte length cannot turn short Russian words into long-word typo candidates. The new negative regression initially caught that fallback and now passes. Seventeen unit tests, the full PostgreSQL integration, formatting and strict Clippy passed locally; this final source fix passed full Linux CI in run https://github.com/berkayhuz/lingo/actions/runs/41304675347 at `4fe086b`.

## Final source verification

GitHub run https://github.com/berkayhuz/lingo/actions/runs/41304675347 completed successfully at `4fe086b`, covering all 17 Rust unit tests, the expanded PostgreSQL integration, isolated source regeneration, Python parity tests, formatting/Clippy, OpenAPI/live response checks, image build and actual Compose startup/restart/backup/restore. Subsequent handoff edits are documentation, contract prose and recorded measurement artifacts only. Temporary native test services are stopped and their synthetic data/dumps are retained. No production action, merge or source/frontend modification occurred.

## Frontend integration continuation — account contract

Read PR #2's status and real HTTP adapter directly from `origin/agents/frontend`. Its snapshot predates modules/teaching/locale/admin support; those adapter gaps need frontend changes. Added migration 0007, explicit onboarding completion, registration/profile display name, authoritative role/roles/created_at, and persistent presentation preferences with a compatible PATCH endpoint. Profile rejects role injection; existing admin enforcement remains server-side. The integration checklist records every reported gap and actual endpoint/dependency. Provider verification is still separate from local persistence tests.
Account verification: 17 unit tests passed; expanded PostgreSQL test passed after correcting the expected status for rejected unknown profile fields to Axum's structured 422. Strict Clippy, formatting and full OpenAPI validation passed. No real registration/challenge/email delivery was performed. Contract 0.3.0 is ready for frontend type regeneration.

### Core practice integration

Added persisted version-pinned placement, vocabulary and spaced-review sessions. Placement samples three automatically assessable source questions per level and advances through consecutive 2/3 passes; its recommendation is explicitly diagnostic, not a validated CEFR certificate. Vocabulary uses preserved source words/meanings with stable IDs; review consumes actually due question records. Practice earns zero XP, does not mark lessons complete, and updates review intervals transactionally once per answer. All sessions are owner scoped, resumable and idempotent. No writing/media-dependent question enters these automatic sessions.

Verification: 17 unit tests and expanded PostgreSQL integration passed all three modes, duplicate start/answer/completion, changed-input conflicts, owner denial, incomplete completion, persisted vocabulary intervals and placement recommendation. Strict Clippy/formatting and full 39-operation OpenAPI validation passed. Frontend adapter still needs new routes/types and capability updates.

### Reports and account management

Implemented idempotent question/answer issue reports bound to immutable content versions, own-report listing, editor/admin report lists and explicit resolution notes, plus admin lesson listing alongside existing correction publication. Reports never modify official answer keys. Added password-reauthenticated account deletion: revoke sessions immediately, remove private learner state/reports/jobs/tokens, and retain only a pseudonymized tombstone plus durable R2 cleanup until actual object deletion succeeds. Missing R2 credentials leave `cleanup_pending=true`; published shared content keeps nullable attribution rather than deleting curriculum.

Verification: 17 unit tests and expanded PostgreSQL integration passed reporting retries/conflicts/isolation, administrative denial/resolution, password/CSRF deletion checks, immediate private-state removal, explicit missing-provider cleanup failure, synthetic-only final cleanup and other-user survival. Strict Clippy, formatting and 45-operation OpenAPI validation passed. No real R2 deletion or email delivery was claimed.

### Listening alternatives and resume integration

Inspected all 24 MP3s with Mutagen: parseable mono 24 kHz MP3 metadata, 154.94–644.66 seconds, no embedded transcripts. No source sidecar transcripts or question identifiers establish a verified mapping, so zero URLs/mappings are fabricated. `docs/AUDIO_COVERAGE.md` records counts by all 11 question types and remaining review dependencies. Questions now declare explicit audio status/nullable URLs and assessment mode. A persisted, idempotent `cannot_listen` dictation skip gives zero XP/correctness/accuracy credit and does not block completion; writing/media remain unassessed. Session responses now return version/locale-pinned questions, prior feedback and skip IDs so the frontend need not reload latest content to resume. Completion includes mistakes and explicit unassessed/skipped counts. Curriculum summaries include kind/recall.

Verification: 17 unit tests and PostgreSQL integration passed skip isolation/retries/non-listening rejection, resume records, null unverified audio and actual completion after a skip. Strict Clippy/formatting and full OpenAPI validation passed. Real reviewed audio mapping and R2 publication remain blocked on human listening/transcript/segment review and credentials; technical metadata is not semantic verification.

Integration hardening follow-up: credentials reject unknown fields; published-draft retry detection uses immutable publication time so deleting a reviewer cannot turn a published version back into an unpublished draft. Added practice-answer rate limiting. The combined integration fixture initially exceeded the 120/minute limit by replaying three visits in one burst; test-only rate buckets are now cleared between visits, with production limits unchanged. Full 17-unit/PostgreSQL suite passed after this correction; strict Clippy passed. The earlier listening commit's verification referred to the preceding passing run; this follow-up records the newly introduced rate-limit test failure and actual passing rerun explicitly.

### Combined deployment check queued

Added CI smoke verification of frontend PR #2 at exact revision `509de072927c36e944d628bb6a6c5d4916d30073`. It archives only frontend-owned files into a disposable external directory, builds the original Dockerfile without edits, and starts the existing web profile to check frontend health/login HTML, Caddy API routing, 254 real lessons and unauthenticated denial. This does not simulate provider login or claim the adapter supports newly added features. Shell syntax and web-profile Compose config passed locally; Linux execution is queued because local Docker remains unavailable.

Preference-contract correction: split read-only preference output from PUT input and accepted optional saved presentation/goal fields in the existing PUT route. Omitted new fields retain prior values; onboarding cannot be set through a preference write. Added an integration assertion for PUT theme/goal persistence. Seventeen unit tests, full PostgreSQL integration, strict Clippy/formatting and OpenAPI validation passed. This keeps older frontend core-only preference requests compatible while enabling regenerated clients.

### Authenticated wire-contract verification

Captured only synthetic integration response bodies (not request passwords/cookies) in an optional test trace and validated all 272 responses against the maintained OpenAPI schemas. This covers actual account, lesson, practice, reporting, administration, deletion, skips and error payloads beyond the existing public-read smoke checks. Added this validation and deterministic MP3 inspection to CI. Local PostgreSQL run and all 272 schema checks passed; trace remains outside source control under `/tmp`. Full web/container checks remain queued on Linux.

Deletion/placement integration follow-up: delay external object cleanup for six minutes so already issued five-minute upload tickets expire before final deletion; retained short-lived download tickets expire within one minute. Reject new media ticket creation after account tombstoning. Added a test for the cleanup cooling period. Account responses now expose the persisted diagnostic placement result so it survives reload/device changes. Full 17-unit/PostgreSQL suite, 273 response-schema checks, strict Clippy and formatting passed locally. Actual R2 deletion still requires credentials and is never inferred from the synthetic cleanup test.

Final cleanup privacy check: pending-deletion tombstones now clear placement, goal, display name, role and saved presentation/study preferences immediately. The database regression verifies the scrubbed tombstone before synthetic object cleanup, not only final row deletion. Seventeen unit tests, PostgreSQL integration, all 273 response schemas, source regeneration, five Python tests, strict Clippy and full OpenAPI validation passed locally. Linux combined-deployment run for this final source change remains pending.

## Observed final Linux integration result

Run https://github.com/berkayhuz/lingo/actions/runs/41307546015 at `a442d7f` completed with **overall failure at the frontend image build**, not at backend verification. All Rust/PostgreSQL tests, 273 actual response schemas, source/audio regeneration, OpenAPI, backend Docker build and backend Compose migration/startup/restart/backup/isolated-restore steps passed. The final smoke step fetched frontend PR #2 revision `509de072927c36e944d628bb6a6c5d4916d30073` unchanged and failed at Dockerfile line 5 (`RUN npm ci`): TypeScript 6.0.3 conflicts with openapi-typescript 7.13.0's peer `typescript ^5.x`. The current overrides entry did not resolve npm's peer check. Frontend/Caddy startup was therefore **not executed**. No --force/--legacy-peer-deps bypass or replacement frontend was introduced, and no frontend file was edited. The frontend owner must reconcile the dependency/lockfile, regenerate the current contract types and rerun this deployment check. PR #1 and the checklist report the blocker explicitly.

## Turnstile blocker continuation

Read the latest frontend status and auth/e2e code directly at `1812f677efb96cfe7b9afafd7f97982f54a9c403`. Rechecked official Cloudflare testing and Siteverify documentation; direct live requests reproduced `example.com`/missing action for the public pass key, failure for the fail key and timeout-or-duplicate for the spent key. Added explicit loopback-only official-test mode, strict startup validation, production rejection and a separately explicit non-delivering local outbox so API registration does not hit the next missing-Resend blocker. Strict production hostname/action checks and real Siteverify calls remain mandatory.

Verification: 20 unit tests, existing PostgreSQL integration and a new live-Cloudflare API registration/login regression passed without database-seeded identities. Missing/malformed/failing/spent tokens, wrong passwords, production/test-mode boundaries and configuration mistakes were covered. Outbox persistence was checked with no delivery attempts. Strict Clippy/formatting passed. Exact setup and provider caveats are in TESTING_AUTH.md. Audio fixture work and combined UI verification follow separately; real curriculum audio remains unverified.

### Isolated listening-skip fixture

Added an explicit non-curriculum `[TEST ONLY]` synthetic lesson and 100 ms generated tone behind `TEST_AUDIO_FIXTURE=true`, `APP_ENV=test`, loopback origin and disposable *_test database validation. The seed command writes an immutable fixture version only, never a current curriculum pointer or R2 object. Existing frontend audio rendering can use the known fixture WAV with explicit test_only/provenance metadata; this does not verify any real curriculum speech. Normal curriculum audio counts remain unchanged at zero verified mappings. The tone cannot receive a typed-answer score; fixture control/skip earn zero XP, no review and no curriculum completion. All fixture reads and sessions are hidden with the flag off, and production rejects test settings.

Verification: 20 unit tests, existing PostgreSQL integration and the live official-key registration/login test extended through the real fixture lesson/session/skip/completion routes all passed. The fixture was seeded twice without duplicate publication; original curriculum remained exactly 254 lessons. Strict Clippy/formatting passed. Actual unchanged-frontend browser proof follows in the deployment/e2e check.

### Real browser and Docker verification of the reported blockers

Pinned the unchanged frontend PR #2 revision `1812f677efb96cfe7b9afafd7f97982f54a9c403`; its npm peer issue is fixed upstream. Added a dedicated public-test-key Compose environment/loopback-port override and a browser runner outside both worktrees. At 1280×900 and 393×851, actual Cloudflare widgets, frontend registration/password login and Rust/PostgreSQL handlers succeeded without seeded identities or response interception. The existing UI submitted the synthetic lesson's real skip/completion endpoints; zero XP, unassessed listening, no curriculum fixture publication and explicit unsent/unverified email were asserted. No real curriculum audio mapping or provider email delivery is inferred.

`scripts/check_turnstile_e2e.sh` passed twice for the browser paths; the final run also passed PostgreSQL/backend restart and custom-format backup/isolated tmpfs restore, with 254 current lessons, two browser-registered users and ten migrations. All services were stopped with volumes retained; nothing was deployed or published. Backend CI now installs pinned Chromium and runs this same check. Remote Linux execution for this commit is pending; local Docker was actually available and exercised.

Final verification: 20 Rust unit tests, both disposable PostgreSQL integration suites (including actual public-key Siteverify), 273 OpenAPI response checks, all 47 contract operations/full schema validation, five Python migration tests, deterministic curriculum/source/audio regeneration, formatting, strict Clippy and shell/JavaScript/Compose syntax checks passed. Exact commands/configuration and limitations are in TESTING_AUTH.md and the updated integration checklist. Production-key token expiry/replay, actual Resend delivery and R2 workflows still need staging credentials. Human audio/transcript/segment review remains required; 3,635 questions are automatically assessable, 179 dictations media-dependent, 171 writing activities review-only, and C2 is still a target. Next step: frontend owner can adopt the exact test environment/fixture route; inspect the new Linux CI result and perform real-provider staging checks when configured. No frontend/source changes, merge or deployment occurred.

Login denial follow-up: extended live official-key regression to an existing, API-registered account. Missing/malformed tokens and official failed/spent responses cannot issue cookies or create auth-session rows even with the correct password. The first added assertion used the wrong table name; corrected it to auth_sessions and reran the live suite successfully. Strict Clippy passed; the preceding full suite remains applicable to unchanged runtime code. This is additional negative coverage, not real-token replay certification.

### Confirmed Linux result for official-key configuration

GitHub Actions run https://github.com/berkayhuz/lingo/actions/runs/41312538011 completed successfully at runtime/test revision c50c739. It passed Rust/PostgreSQL/live official-key tests, all schema/source/audio checks, release backend/frontend image builds, Compose migrations/restart/backup/isolated restore, Caddy smoke, and the official-key browser registration/login plus synthetic listening skip/completion checks. The previous pending Linux verification is now resolved. This run pins unchanged frontend 1812f67 and does not include the subsequent frontend retry regression/fix being verified on agents/frontend; that evidence belongs in FRONTEND_STATUS.md. Real customer-key/Resend/R2 staging and human curriculum-audio review remain pending. No merge or deployment occurred.

## Authorized production publication preparation

User authorized publication at lingo.huzstudio.com on huz-frontend, with supplied real Turnstile/Resend credentials (never committed). DNS resolves to the supplied server; huzstudio.com is verified in Resend and a Lingo-specific signed webhook was created with its secret stored privately. Sender confirmed as Lingo <noreply@huzstudio.com>. R2 details are pending user input. Existing host Nginx, other applications and legacy english.huzstudio.com must remain untouched. Added a project-isolated HTTPS Caddy override plus a new-host-only Nginx template; no shared network/volume or public DB/API port. Runtime/frontend source revisions remain 102c498/20fda4c, assembled outside worktrees without merging. AMD64 images are building locally to avoid compiling on the shared two-CPU server. Publication, production provider flows and backup evidence are not yet claimed; final results follow separately.

Deployment preparation checks: Compose host-edge configuration and shell syntax passed; the dedicated Caddy configuration validated in its actual container. The new hostname's Let's Encrypt certificate was issued (expiry 2027-01-30), existing host Nginx validation/reload passed, and certbot.timer is active. These are real setup results, not yet proof of application availability. Added explicit project-scoped release/backup helpers and a daily local-backup timer; encrypted off-server backup/alert destinations are still pending.

## Published production result — November 1, 2026

The user explicitly authorized publication at **https://lingo.huzstudio.com**. This supersedes earlier “do not deploy” scope for this publication only; PRs remain open and main is unchanged. Separate `/opt/lingo-platform` / Compose project `lingo-platform` runs backend 102c498 and frontend 20fda4c as locally built Linux AMD64 images. Host-edge configuration comes from ce196e3 plus the recorded digest/timezone follow-up. The archived application release is ce196e3-20fda4c; no legacy/source assets or old user progress were copied. Secrets reside only in mode-0600 shared production configuration. Runtime is production/strict/resend, with test audio disabled.

Actual availability/security checks passed over verified public HTTPS: frontend/API readiness, Turkish/Russian response schemas, 254 lessons, protected/admin route denial, no answer keys in initial question payloads, fixture routes 404 and official dummy-token registration/login 403. The denied synthetic identity has zero user rows. `uv run --with jsonschema python scripts/check_production.py` reproduces these checks without creating an account or altering progress. Safari's normal browser completed real Turnstile automatically; the automated Chromium attempt did not obtain a token and was not counted as passing. The user independently registered and logged in through the live UI. Database evidence shows verified accounts and two provider-accepted jobs with `delivery_status=delivered`, backed by two HMAC-verified email.delivered events. Counts only were inspected; no personal email/token/password was recorded here. Real expiry/replay/browser-provider failure staging cases remain separate from this successful registration/login.

Isolation confirmed: the five pre-existing container IDs match the recorded pre-publication snapshot (legacy English plus admin/dine/account/auth); they remain running. Public 80/443 stay owned by host Nginx; only a new-host vhost was added. Nginx verifies upstream TLS against the dedicated Caddy CA on loopback 13443; database/API/frontend have no host ports. Let's Encrypt certificate expires 2027-01-30 and Certbot renewal timer is active. Current image digests: backend b0b9ed4e24e4bcb46b438ea0fc7a3e39f6e80744313086b7a4376f56b167c5fe; frontend 270d719c86a7492b78ad963d965253a37ace66dcd609096e6ede6f5d41a5de8d; PostgreSQL 839fbb5a4942a7758dd93e18b42ea5649807491a0545b5eeeb8f0b8bb11857a5; Caddy e70b164da81ef698b3ad19af799ea6086ce6d9e48ed4079eb9fe26f6fbf14ee5. Infrastructure images are pinned in production configuration. Resource snapshot: backend 44 MiB, worker 4 MiB, Caddy 47 MiB, frontend 63 MiB, PostgreSQL 63 MiB; this is idle memory observation, not a load/capacity benchmark.

Backup evidence: root-only custom dump plus SHA-256 verification passed. Actual restore into the separate tmpfs restore-db recovered 254 current lessons and ten migrations; restore-db was stopped afterward. The initial non-root redirect was denied as intended by file permissions; rerunning the read as root completed restore without relaxing permissions or touching production db. Daily local backup timer is enabled at 03:30 Europe/Istanbul plus up to 15 minutes jitter. Encrypted **off-server** backup destination/retention and external monitoring/alert recipient remain pending, not implied by local backups.

R2: user supplied credentials and created the separate private bucket, granting object read/write for both `lingo-huzstudio` and `lingo-huzstudio-private`. Runtime credentials were installed privately; the control API token is not in the app environment. Both buckets passed actual PUT/HEAD/conditional COPY/presigned GET and DELETE; post-delete HEAD confirmed 404. Only clearly synthetic deployment-check text was used; no curriculum/personal files were uploaded. Unsigned S3 access was rejected (400). This does not certify public/custom-domain settings: object-only credentials cannot inspect/change those settings or CORS. Browser PUT preflights currently return 403 for both buckets; user was asked to apply exact-origin CORS and keep public domains disabled. Full authenticated media API/browser-upload/delete and account-cleanup flows remain unverified until CORS/privacy setup is resolved. Production has zero media_upload rows and no synthetic audio lesson; all real curriculum audio mappings remain pending human review.

Next concrete steps: finish R2 CORS/private-domain confirmation and rerun browser preflight/media workflow; configure encrypted off-server backup and alert destination. C2, real curriculum audio and writing/pronunciation scoring remain unavailable. Do not merge PR #1/#2 or modify main as part of this publication.

### R2 CORS setup resolved

User applied exact-origin CORS on both buckets and confirmed public development/custom-domain access remains disabled. Rechecked the actual S3 preflight path with signed PUT URLs: lingo.huzstudio.com receives 204 plus the exact Access-Control-Allow-Origin on both buckets; an unrelated origin receives 403. The earlier browser CORS blocker is resolved. Object-only credentials still cannot independently inspect bucket public-domain configuration, so that part is user-confirmed rather than API-audited. Provider S3 CRUD and CORS are verified; the frontend currently has no media-upload client flow, so end-to-end authenticated media API/browser upload/account-deletion cleanup remains a separate integration task. No curriculum media was published or marked reviewed.

Final recovery check used a fresh post-registration backup (`lingo-20261101T145644Z.dump`): isolated restore recovered 254 lessons, ten migrations, two accounts and two delivered email-job records. Restore-db was stopped; production readiness stayed green. PR #1 and PR #2 now include the explicitly authorized publication and its remaining limitations. Backend/foreground production image revisions remain unchanged; documentation/configuration follow-ups do not imply a rebuild of application code.

### Authorized administrator provisioning — November 1, 2026

At the user's explicit request, granted admin to the two specified existing active production accounts. A single guarded transaction verified both accounts existed and were not pending deletion, updated exactly two rows and confirmed both persisted admin roles before commit. Account identifiers are deliberately omitted from this public handoff. Backend identity loads the current role from PostgreSQL for every authenticated request; refreshing the frontend reloads its navigation state. No account/session creation, credential change, source change or deployment was needed. Verification was the actual transactional database result and inspection of the existing identity query; no new browser login or runtime test suite was run for this data-only operation.

## Authorized A1–C1 curriculum expansion in progress

User requested substantial, source-informed original teaching through C1 rather than a handful of lessons, and confirmed that the other model will wait until this work is handed off. Initial completed content batch: 60 original lesson source records, 15 each at A1/A2/B1/B2, with bilingual Turkish/Russian explanations, outcomes, examples, original English reading passages/dialogues, contextual vocabulary, authored comprehension/grammar checks and unscored writing/mediation tasks. Total original reading text in this batch: 4,352 English words. This is source authoring, not yet imported/deployed or independently expert-reviewed. C1 authoring, content compilation, app integration and feature work remain active; no new runtime/API/frontend changes or production import has occurred.

Reference registry records Council of Europe CEFR design concepts, British Council grammar/listening scope and Cambridge English Grammar Today usage references. Publisher exercises, definitions and recordings are not copied; dictionary URLs are lookup aids rather than per-entry human verification or endorsement. C1 remains separate from C2 expansion. Two new structural quality tests passed for unique passages/prompts, bilingual fields, band-dependent passage length, nonempty rationales, valid distinct MC alternatives and writing-task metadata. Legacy assets/content and user progress are unchanged. Compiler implementation remains in progress and is not included in this content-only checkpoint.

### Complete authored course bundle and persistent integration

Completed 75 new original A1–C1 lessons (15 per band), 825 activities: 675 server-assessable reading/grammar/contextual-vocabulary/word-order exercises and 150 explicitly human-review writing/mediation tasks. A separate deterministic compiler/report keeps all 254 legacy lessons and source files unchanged. Combined explicit imports produce 329 lessons and 4,810 activities; C2 and verified audio remain unavailable. Every new lesson has bilingual teaching/examples, a substantive original English reading text, dialogue, contextual lexicon, rationale and source registry. Levels are editorial targets, not validated certification; independent human content/translation review remains pending. See EXPANSION_REPORT.md for actual counts and complete lesson inventory.

Added explicit `import-expansion --dry-run`/`import-expansion`: transactional immutable versions, idempotent retries, separate stable namespaced IDs/reserved numeric compatibility IDs, preserved legacy hashes and protected published editorial corrections. Only imported lessons create the fifteen new course modules. Public teaching now carries optional provenance/outcomes/review metadata; full answer keys remain server-side. Contract 0.4.0 preserves existing 47 routes and compatibility.

Verification: 21 unit tests passed, including every canonical answer and every MC distractor for all 75 lessons in both locales (1,350 automatic question/locale pairs). Real PostgreSQL expansion flow passed preview/no-write, import/rerun, original hash preservation, 329 lessons/15 actual modules, A1/TR and C1/RU session assessment/resume/isolation/idempotent completion, unassessed writing counts, persistent progress and editorial protection. Existing PostgreSQL and live official-key suites also passed; 273 old response schemas, full OpenAPI validation, eight Python source/quality/parity tests, deterministic compiler check, formatting and strict Clippy passed. Initial new integration assertions incorrectly expected four rather than three general references and a nonexistent feedback.correct field; corrected to the real contract before the passing run. No production import/deploy has occurred yet. Learner-facing provenance/writing and administrator creation/review interfaces are next; writing is not presented as automatically assessed.

### Human writing feedback and new-lesson administration

Added two additive migrations and nine operations in the same 0.4.0 contract. Learners can submit version/locale-pinned open writing with immutable operation IDs, read only their submissions and receive human staff feedback. Submissions/reviews never award XP, correctness or lesson completion. Staff cannot review their own text; feedback is substantive, bounded and cannot be silently overwritten. Retry of a submission returns its exact original response even after later review. Account deletion removes all private writing text/cached responses and unpublished authored drafts.

Editors/admins can now create genuinely new bilingual lesson drafts with HTTPS reference metadata, stable namespaced question IDs and server-assigned numeric IDs/hashes. Drafts stay absent from learner curriculum until a different administrator publishes. Publication, changed-body conflicts and role denial are transactionally enforced. Neither publication nor staff writing feedback claims external expert certification. Existing correction routes remain compatible.

Verification: the expanded PostgreSQL integration passed learner isolation, pending/reviewed state, duplicate/changed requests, invalid writing/question rejection, independent review, unchanged XP, private-data deletion, role denial for creation, hidden unpublished content, server-assigned IDs, independent/idempotent publication, immutable creation replay after publication, invalid C2 rejection and pending-draft cleanup while retaining published content. All 21 Rust unit tests plus existing PostgreSQL/live official-key suites passed, 273 original response schemas and full OpenAPI validated, formatting and strict Clippy passed. An initial test tried to call the private password-hashing helper; it was replaced with test-local Argon2 rather than exposing runtime internals. Frontend interfaces and actual publication of this expansion are still in progress.

Contract detail: vocabulary teaching entries now explicitly type the optional official dictionary lookup URL already present in original lesson data. It is a lookup aid, not a copied definition or verified dictionary endorsement. Structural contract validation passed; no runtime or provider change is involved.

### Explainable mistake recommendations and authoring quality gate

Added owner-scoped `/learning-insights`, based on the latest answer per lesson/question within the last thirty days. It lists remaining wrong questions by lesson and exercise type, not a proficiency/CEFR score; a subsequent correct answer removes that recommendation. No extra XP or progress mutation occurs on reads. Expanded new-lesson validation now requires band-dependent original reading length, three translated examples, four contextual vocabulary entries and a four-turn dialogue in both teaching projections, preventing nearly empty lessons from reaching publication.

Verification: PostgreSQL expansion flow passed wrong-answer recommendation, other-user empty results and removal after a later correct answer, alongside all prior writing/publication cases. Formatting and strict Clippy passed. This adds the 57th operation to contract 0.4.0. Frontend source/provenance, writing/review and guided new-lesson forms are being integrated on the separate frontend branch; nothing in this paragraph claims their e2e verification or production publication yet.

### Expansion contract and negative-quality regression

Added actual response-schema capture for the original-course integration suite: all **91** new response bodies validate against the same OpenAPI contract, alongside **273** existing response bodies. CI now repeats both checks. Authoring regression additionally rejects insufficient reading text, missing vocabulary, empty translated examples and unsafe source URLs. The first negative fixture accidentally changed a lesson ID without its question IDs and correctly hit the earlier identity check; fixed the test setup before the passing run. Trace paths follow the contract's server-relative paths.

Verification: all 21 unit tests, the complete disposable PostgreSQL suite and live official-key Siteverify suite passed again; all 364 response schemas, eight Python tests, deterministic expansion compilation, OpenAPI validation, formatting and strict Clippy passed. Public smoke tooling now supports `--expect-expansion` and checks access denial for new writing/insights/authoring routes. Its Python syntax was checked; expanded live content is **not** claimed by this checkpoint. Runtime code remains a6b808e; the new test and smoke-tool commit does not change that image. Frontend production-image verification and final paired release/handoff follow.

### Module-summary read optimization and paired-image verification

The complete frontend production-Docker suite passed **43/43** twice (3.8 and 4.3 minutes) against a6b808e and frontend 58d7f0c, including actual-UI registration/login, provider failure/retry, independent writing feedback/new-lesson publication, remaining mistakes and synthetic listening skip. The latest frontend details are on agents/frontend; no verified curriculum audio, automatic writing score or C2 is implied.

A mixed loopback load run exposed avoidable full authored-payload reads in module listing. Changed that query to project only module identity, level, title and lesson ID in PostgreSQL, preserving actual imported/publication state and localized titles. Full Rust/PostgreSQL/live Siteverify suites, formatting and strict Clippy passed after the change. Before/after controlled measurement and Docker restart/expanded restore are still running and will be recorded separately. CI deployment/browser checks now pin the real frontend 58d7f0c and import/restore all 329 curriculum lessons, rather than exercising only the legacy subset.

### Revision-aware curriculum cache

The projection change reduced unnecessary answer-payload transfer but did not materially improve a contended Docker load run. Added a bounded public curriculum cache per locale, revalidated on **every** request against actual current lesson IDs, immutable content hashes and positions. No learner/private response is cached. A changed publication/import invalidates immediately; unavailable PostgreSQL is not masked by cached success. This avoids repeatedly decoding large teaching payloads for an unchanged catalog without a TTL or external cache service.

Verification: all 21 unit tests, all disposable PostgreSQL suites and live official-key cases passed. Integration now explicitly warms the catalog, publishes a new lesson, verifies 330 real lessons immediately, and checks TR/RU cache separation. All 93 new response bodies validate alongside 273 existing bodies. Strict Clippy passed after collapsing a nested condition it flagged. Final Docker build, controlled measurements and paired browser/recovery evidence follow; the current production application remains unchanged.

### Final remote CI confirmation

GitHub Actions run https://github.com/berkayhuz/lingo/actions/runs/41328756373 completed successfully at **0f0561b208ef96c36b5cfe144d8d70610f23c077**. Every verify step succeeded. This resolves the pending Linux validation in prior checkpoints; runtime remains a8986ea / frontend 58d7f0c. The separate full 43-test frontend suite is the local production-image evidence recorded above, while backend CI runs its smaller dedicated official-key browser/recovery checks against that pinned frontend. Both isolated worktrees were clean and fully pushed before this evidence-only update; PRs remain open. No production publication or merge occurred. Opus may start after fetching the latest branch tips and reading this handoff.

### Level-first learner ordering for original lessons

Original-course lessons were imported at positions 10000+, so the curriculum response (and the frontend's "next lesson") listed every original A1 lesson after legacy C1, and vocabulary practice/listing reached their words last. Curriculum, vocabulary listing and vocabulary-practice snapshots now order by level, then authored position (`content::LESSON_ORDER`); stored positions, IDs, imports and editorial protection are unchanged. Within a level, legacy lessons still precede original ones — the pedagogical relationship between the two courses remains an open product decision.

Verification: 21 unit tests and all three disposable PostgreSQL suites (learning flow, expansion flow with a new level-monotonic ordering assertion, live official-key Turnstile) passed locally against a fresh `_test` cluster; `cargo fmt` applied. Strict Clippy, OpenAPI and Linux CI were not rerun for this query-order change (no contract or schema change).

### Adaptive learning engine (contract 0.5.0, migration 0013)

Added `backend/src/learning/` (errors, topic, plan, store, api) per docs/LEARNING_ENGINE.md: per-answer `exercise_attempts` with response time and classified error type, `topic_progress` with mastery/bands/learned status/spaced schedule/decay, `GET /daily`, `POST /daily/sessions` (practice mode `daily` with interleaving and follow-up questions after mistakes), `GET /learning/profile`, short TR/RU error hints in assessments, account-deletion cleanup, and a `rebuild-learning-state` command. Migration 0013 is additive and backfills existing lesson answers as attempts; run `rebuild-learning-state` once after deploying to derive topic state from them.

Verification: 38 unit tests (17 new engine tests), all four disposable PostgreSQL suites including the new `learning_engine` flow (classification, timing, retry fingerprint, isolation, daily plan/session, follow-up position, replay equality), strict Clippy, formatting, `validate_contract.py`, `openapi-spec-validator`, and 380 traced response bodies (273 learning-flow, 93 expansion, 14 learning-engine) validated against the updated contract. Linux CI and Docker checks were not run. Migration 0013 was also applied with psql to a separate database already migrated to 0012 with synthetic answers: backfilled attempts carried question types from the pinned payload, local study days (America/New_York) and per-question attempt numbers, and skipped a pending-deletion account. Not covered: listening/speaking/reading measurement.

### Content tagging (contract 0.6.0, migration 0014)

Added `content/concepts.json` (58 curated grammar concepts spanning legacy and original lessons, with TR/RU titles, prerequisites and answer patterns) and `learning/tags.rs`, which derives each question's skill (grammar/vocabulary/reading/listening/writing) and concept without rewriting content files. Attempts now store skill and concept; the profile reports reading from comprehension answers and `weak_concepts`; review/weak/follow-up practice can use same-concept questions from related lessons; `GET /daily` adds `prerequisite_gaps` (guidance only). Mixed checkpoint/test questions are tagged only on a unique best match (233/563 checkpoint, 61/181 test questions); the rest stay untagged. The concept map is drafted by the development agent and needs human editorial review.

Verification: 42 unit tests (concept-map consistency/cycle check, skill rules, checkpoint assignment, coverage floor) plus the ignored coverage report, all four PostgreSQL suites (learning_engine now checks stored tags, weak concepts, no invented prerequisite gaps and re-tagging on rebuild), strict Clippy, rustfmt, contract validators, 382 traced responses against the schemas and the Python migration tests. Linux CI/Docker not run.

### Generated exercise types (contract 0.7.0)

Added `learning/generate.rs` and three practice-only question types modelled on textbook exercises: `match` (word ↔ meaning), `anagram` (spell from letter tiles) and `cloze` (word-bank gaps in a lesson's own reading text). The daily vocabulary slot now introduces new words by matching, spells newly met words from letters and types later ones, and adds one word-bank passage from a practised lesson with a text. Matching/word-bank answers are assessed per item (`item_results`); recognition never lengthens a word's interval. No lesson content or lesson completion rules changed.

Verification: 48 unit tests (generator determinism/edge cases, per-item and exact-spelling assessment, every generated key from all 329 lessons assessed as correct) plus the ignored coverage report, all four PostgreSQL suites (learning_engine answers a real matching exercise and checks same-day word scheduling), strict Clippy, rustfmt, contract validators and 383 traced responses. Linux CI/Docker not run.

Follow-up from visual verification: vocabulary entries listed with alternatives ("start / finish") have a combined meaning, so matching now shows the whole entry and such entries are no longer turned into spelling items (726 instead of 792; they stay in typed recall). 48 unit tests, all PostgreSQL suites and the traced learning responses passed again; Clippy clean.

### Vocabulary groups (contract 0.8.0)

Added `learning/vocab.rs`: ten-word groups per level in learning order, group progress (new/learning/learned/due), word cards, and staged group study sessions (match + spell 1–5, match + spell 6–10, recall all ten). Correct recalls now lengthen a word's interval only when it was due (D-027). Example translations are absent from the source and returned as null (no machine filling).

Verification: 51 unit tests (group shapes, stage composition, unique ids, small groups), all four PostgreSQL suites (learning_engine covers groups, cards, 404, a staged session and the one-step-per-due-date rule), strict Clippy, rustfmt, contract validators and 390 traced responses. Linux CI/Docker not run.

### Device-voice listening practice (contract 0.9.0)

Daily practice now includes listening items voiced by the device (D-028): choose the meaning of a heard example sentence, type a short heard sentence (including the 179 lesson dictation texts) and type the word missing from a heard vocabulary example. The plan reserves 10% for listening and adapts it to the listening score, which the profile now reports from these answers. Lesson dictations stay media-dependent; no recording is claimed.

Verification: 52 unit tests (listening generators, five-way share allocation, listening shift), all four PostgreSQL suites (learning_engine answers a synthesized item and checks skill=listening with the lesson topic unchanged), strict Clippy, rustfmt, contract validators and 391 traced responses. Linux CI/Docker not run.

Follow-up from visual verification: words and listening items were appended after all topic questions, so a session ended with a block of listening. Topic questions are still interleaved, and vocabulary and listening items are now spread evenly between them (`plan::spread`). 53 unit tests, all PostgreSQL suites and the traced learning responses passed again; Clippy clean.

### Speaking practice (contract 0.10.0)

Added `learning/speaking.rs`: dialogue-based speaking questions with model answers, rule-based feedback (max three points, grammar first, zero false flags on 805 authored lines), `GET /speaking/prompts`, stateless `POST /speaking/feedback`, and one closing speaking question in daily practice (device voice reads it; answer is `needs_review`, unscored, excluded from accuracy). Pronunciation/fluency are reported as not assessed (D-029).

Verification: 58 unit tests (prompt extraction, each rule, no false flags on correct answers or authored dialogue, target-structure and length rules), all four PostgreSQL suites (learning_engine answers a daily speaking question, checks feedback and that no attempt is recorded, and exercises the prompts/feedback endpoints and 404), strict Clippy, rustfmt, contract validators and 395 traced responses. Linux CI/Docker not run.

Follow-ups from visual verification: (1) follow-up questions inserted after a late mistake could land behind the closing speaking question; they now always come before it (integration-tested). (2) "She finish at eight" got both the third-person point and "use the lesson's structure", although the learner had tried the structure; the target-structure suggestion now appears only when no more specific point was found. 59 unit tests, all PostgreSQL suites and the traced learning responses passed; Clippy clean.

### Open answers for personal questions

"Where are you from? (kendi şehrinle cevapla)" required the key's example city ("I'm from Istanbul."), so "I'm from bursa" was marked wrong. Added `backend/content/open-answers.json` (reviewable templates with a free `{x}` slot) for the four questions that ask for the learner's own information — 92-14 (country), 98-15 (city), 91-14 (get-up time), 118-15 (what you are wearing). The words around the slot are assessed as usual; anything non-empty is accepted in the slot; correct personal answers get no "standard spelling" guidance. Other questions are unchanged.

Verification: 60 unit tests (slot acceptance/rejection cases, every template tied to a ready question whose authored keys still pass) plus the ignored coverage report, all four PostgreSQL suites (learning_engine answers 98-15 with "I'm from bursa" through the lesson API: correct, empty guidance), strict Clippy, rustfmt and 400 traced responses.

## Multilingual teaching and Piper audio — 2026-11-02 (contract 0.11.0)

The user requested Turkish/Russian equivalents for English words and spoken lessons, and confirmed personal/non-commercial use. Added `study.rs`, source-hash-bound `study-translations.json`, optional lesson/vocabulary teaching fields, a read-only current-database/bundled export, a resumable offline Piper builder and a catalogue-only WAV route. No arbitrary-text synthesis endpoint, Python inference service, lesson reimport, migration, grading/XP change or production-data operation is introduced. Generated media/models stay under ignored `generated/`; source assets and secrets are untouched.

Both support languages now have 701 example translations, 1,302 word meanings and 291 existing native explanations. Added complete drafts for greeting lesson 83 and the new-neighbour lesson (including its reading), plus three Russian entries with explicit source-bound English-label aliases. English-label matching, including aliases, prevents translated-array reordering from attaching another item's meaning. All translations remain unreviewed. Missing counts per language: 989 vocabulary examples, 796 dialogue turns and 128 readings; the API/UI/report expose these gaps. This does not complete all multilingual lesson content or enable the 179 original media-dependent dictations.

The generated local pack contains **4,467 distinct language/text assets / 8,934 normal+slow WAVs / 1,777,095,048 audio bytes**. Every clip was revalidated for identity, checksum, non-empty mono PCM and coverage against a fresh read-only export of the 329 current lessons. Piper 1.8.0, pinned voice revisions, model hashes, synthesis lengths 1/1.35 and licence notices are recorded. Voice selection: Turkish DFKI (dataset CC BY-NC-SA 4.0) and Russian Denis (dataset CC0); see `docs/MULTILINGUAL_STUDY.md` and the generated `NOTICE.md`. CPU inference used 2 threads initially and a measured faster 4-thread resume for the remaining explanations. The builder resumed after an intentional interruption with verified cached clips preserved.

Verification: 10 Python tests; full Rust suite including the manual coverage test and all four disposable PostgreSQL integration suites (including official Turnstile test-key auth); strict Clippy/rustfmt; contract reference/path checks; 273 traced JSON responses; 7 live API response-schema checks; read-only 329-lesson export; and full WAV verification. Study-specific tests cover source alignment, missing languages, stale additions, annotated English aliases, audio identity, missing files, traversal/tampering and exact served bytes. The local PostgreSQL cluster is isolated under /tmp on port 55436; no pre-existing database was reset.

Frontend work was implemented in the sibling frontend worktree: Turkish/Russian/both selector, native explanation/example/word/dialogue/reading text and Piper playback, shared stop/slow behavior and explicit unavailable states. Real Chromium checks used a synthetic local account and an immutable audio-catalogue snapshot, with native normal/slow WAVs (22,050 Hz), readings and vocabulary cards. Mobile 390×844 and desktop 1280×900 screenshots were visually inspected; no uncaught browser errors or horizontal overflow in the passing smoke run. See `frontend/scripts/check-study-audio.mjs` in that workstream. The frontend has 62 passing tests and a passing production Webpack build.

Operation: leave `STUDY_AUDIO_DIR` unset for text-only fallback; point it to a completed read-only pack for audio. The API checks manifest identities, exact filenames, non-symlink file types/sizes and checksum format at startup, then checks canonical paths, WAV signatures and actual checksums before each response. Full-corpus hashing was removed from startup after the first large-pack check exposed unnecessary latency. The optional Compose override mounts a versioned pack read-only; deployment/rollback commands are in the multilingual documentation.

Remaining: human translation/listening review; the explicitly listed translation backlog; real Safari/iOS and low-memory-device checks; R2 publication/serving integration and deployment. Nothing was pushed, uploaded to R2 or deployed. The user's personal/non-commercial confirmation does not establish commercial voice rights. Next concrete step: review the two complete sample lessons and fill the reported source-bound reading/dialogue/example translation backlog, then review generated audio before any separate publication.

Final full-pack live check: all 4,630 present native translation occurrences across all 329 lesson responses had a correctly labelled audio binding. The complete 4,467-asset pack loaded through the normal API state; the seven live response schemas passed again. Final Rust run: 68 unit/manual-coverage tests and all four PostgreSQL integration suites passed. Three localized English annotation aliases are explicit and source-hash-bound, rather than fuzzy matching.

## Complete existing TR/RU teaching content — 2026-11-02 (contract 0.11.1)

User scope: complete missing reading/dialogue/example translations and speech; explicit follow-up authorizes live deployment and commit/push. The before-completion bundle had 3,824 missing native occurrences after classifying one decorative em-dash as formatting. Added 1,912 source-bound pairs (989 vocabulary examples, 796 dialogue turns, 127 meaningful readings). Existing source translations and earlier additions are preserved. All 329 lessons now expose every existing meaningful teaching item in TR/RU: 701 examples, 1,302 meanings, 1,000 vocabulary examples, 805 dialogue turns, 128 reading paragraphs/headings and 291 non-empty explanations per language, 8,454 native occurrences total. No absent section is invented; the 179 original scored dictations remain separately unverified.

Translation drafting used local pinned NLLB-200 distilled 1.3B / CTranslate2 4.8.4 int8, with 493 explicit source-body/sentence corrections, including complete rewrites of the fifteen original C1 readings. The overlay records source English/hash, model attribution and per-language methods: 2,778 machine translations, 786 agent-authored drafts and 260 model-assisted edits among the new native occurrences. Runtime provenance is machine_draft/authored_draft; all remain unreviewed. Sentence-scoped input prevents the observed whole-paragraph omission; segmentation is lossless, protects abbreviations, handles quoted endings/ellipses and forbids truncation. Remaining QA warnings are inspected numeral localizations or Russian lexical-negation/positive-paraphrase equivalents, not human editorial approval. Models/caches stay ignored. Dialogue synthesis now strips transcript speaker labels, with an explicit recipe version to regenerate older clips.

The one formatting-only reading `179:reading:7` is exported explicitly; original text and later indices remain intact. The frontend preserves it visually without speech controls. Added a complete-corpus/source-provenance regression and beginner spelling/surname/currency checks. `check_study_completion.py` audits every manifest WAV or both locale responses for every published lesson, then downloads normal/slow samples for both native languages and every material kind. Native pack generation is ongoing in a separate version directory seeded from the prior pack; no mounted pack is mutated.

Deployment preparation: live target verified as huz-frontend, active release ce196e3-20fda4c, backend 102c498-amd64 (ten migrations), frontend 20fda4c-amd64, 254 current lessons and three accounts. Fresh backup `/opt/lingo-platform/backups/lingo-20261102T131331Z.dump` restored successfully into the isolated tmpfs restore-db. Fourteen migrations applied there using the locally built Linux-amd64 compatible backend 0dd8772; 235 historical attempts backfilled and 19 topic states rebuilt. Aggregate fingerprints of users, 20 sessions, 235 answers/XP entries, 15 completions, 219 reviews and 254 legacy lesson versions matched exactly after rehearsal. Isolated restore-db stopped; production data has not been changed at this checkpoint. Compatible image is installed on the server; source/audio/new runtime switch remain pending.

Verification at this checkpoint: 14 Python tests; complete Rust unit suite and all four disposable PostgreSQL suites, including live official-key Turnstile; strict Clippy/rustfmt; structural OpenAPI checks; frontend 62 tests and ESLint. Final code verification: 71 unit/manual-coverage tests passed; full OpenAPI specification validation passed. Pack/live verification will be recorded below after completion. Production helper now supports release-specific image-only pins and optional read-only native pack, preserving shared credentials. Docker builds cache Rust compilation and exclude generated models/audio. Remaining work: finish/resume final audio pack, full integrity and local UI checks, immutable release/image build, push both branches, compatible rollback preparation, actual live switch and public checks. Human translation/listening review and Safari/iOS remain limitations.

## Published multilingual teaching release — 2026-11-02

Explicit user authorization to deploy and commit/push was executed. Live URL: https://lingo.huzstudio.com . Active release `/opt/lingo-platform/releases/9a1f135-127db8f`, backend `lingo-backend:9a1f135-amd64` / image `sha256:b0017a1619704acfe4c44cac77e14c21e3e666064ff63681ee067ae252331c5e`, frontend `lingo-frontend:127db8f-amd64` / image `sha256:debf652142f44338288753a263c8ac3e18cdb5e042125bba8cd5ff1daf712d7f`. Source revisions remain separate; main was not merged. The earlier 4b72406 candidate was never selected live.

Initial published native pack: **8,259 exact current assets / 16,518 normal+slow WAVs / 3,169,923,848 audio bytes**, installed read-only at `shared/study-audio/9a1f135-20261102` and selected through `shared/study-audio/current`. All WAV identity/PCM/non-silence/duration/hash checks passed locally; every transferred WAV and manifest/notice/coverage checksum passed on the server. Forty-four obsolete draft assets were removed before installation. The old local pack remains intact. No model weights, Python inference runtime, .assets, secrets or learner data were uploaded. R2 publication is not claimed.

The final fresh backup `/opt/lingo-platform/backups/lingo-20261102T160718Z.dump` was checksum-verified and restored in isolated tmpfs restore-db; all account/progress/legacy-content aggregate fingerprints matched production. Rehearsal had already verified fourteen-migration compatibility and topic replay. During actual activation, 0011–0014 applied, exactly 75 new lessons imported with zero protected editorial updates, a second preview was empty, and 19 topic states rebuilt from 235 historical answers. All existing data fingerprints matched exactly: three users, 20 lesson sessions, 235 answers and XP rows, 15 completions, 219 reviews and all 254 legacy lesson versions. No production user/session was seeded and no progress was reset. Restore-db is stopped. Shared provider configuration remains mode 0600 and unchanged; host Nginx/TLS, legacy English and other host applications remain running.

Production verification passed with normal HTTPS certificate validation: frontend/API health, both locale curriculum/lesson schemas, 329 lessons / 75 original courses, protected auth/admin denial, absent answer keys/test fixtures and rejection of dummy Turnstile tokens. A read-only current-database teaching export exactly matched all verified source items. The full public audit checked **658 localized lesson responses**, every native text/hash/audio binding and visible source/alias alignment, plus **24 downloaded normal/slow 22,050 Hz WAV samples**. A browser worker from the actual HTTPS production origin generated a non-silent British slow Kokoro WAV (145,244 bytes, 24 kHz). The exact Linux frontend image also passed authenticated local English UI synthesis (103,244-byte 24 kHz WAV), the expanded native UI smoke and forty fresh mobile/desktop light/dark-system document loads after correcting the metadata/head hydration race. Mobile C1 and desktop screenshots were inspected. There is no production authentication bypass.

`check_study_completion.py` now requires an exact pack (no obsolete or missing assets) and verifies that each localized visible example/word/reading/dialogue finds exactly one source/explicit-alias item, in addition to raw API counts. This audit-only refinement does not change the immutable 9a1f135 runtime image. Backend checks: 71 unit/manual-coverage tests, all four disposable PostgreSQL suites, 14 Python tests, strict Clippy/rustfmt and full OpenAPI validation. Frontend checks: 62 tests, typecheck, ESLint, production Webpack build and the Linux/browser checks above.

Rollback: select `/opt/lingo-platform/releases/rollback-0dd8772-20fda4c-14` and recreate backend/worker/frontend/Caddy through its helper. It pairs the preserved fourteen-migration-compatible 0dd8772 backend with the previous 20fda4c frontend. Never select the old ten-migration backend, delete volumes, reverse migrations or restore over production as routine rollback. The prepared rollback retains current data; the new native pack remains available. Deployment metadata/aggregate fingerprints are stored privately under `shared/deployments/native-20261102`.

Remaining limitations: all new/inherited translations and synthetic audio are unreviewed; human language/listening review, real Safari/iOS and low-memory phones remain unverified. The 179 original scored media-dependent dictations are still separately unverified, and C2 is not claimed. Existing meaningful TR/RU reading/dialogue/example presence gaps are closed. Follow-up work must preserve those distinctions and source-bound invalidation when published text changes.


Final audio quality refinement: an all-pair duration audit found sixteen very short stochastic Piper outputs whose slow file was shorter than normal, despite length scale 1.35. The offline builder now validates the actual pair both on cache resume and generation, retrying the same synthesis recipe up to five times and refusing an invalid pair. A regression reproduces the equal-duration failure and accepts a genuinely longer clip. All fifteen Python tests pass. The new exact pack `shared/study-audio/9a1f135-20261102-v2` has **8,259 assets / 16,518 WAVs / 3,169,807,112 bytes**, with every slow clip longer than its normal counterpart. Only sixteen pairs were regenerated; 34 changed files (about 13.6 MB including manifest/checksums) were transferred into a new hard-linked server version with unlink-before-write. Both new and previous server packs passed all checksums, proving the earlier pack stayed intact. The API uses no-store for audio, so unchanged text-key URLs do not retain the older short clips in browser cache. This offline-builder/audit refinement requires no backend-image change. The v2 pack is selected with API recreation; exact runtime revisions remain backend 9a1f135 / frontend 127db8f.

Final v2 live verification passed: all sixteen corrected pairs (32 actual WAV responses) matched the new manifest hashes and had longer slow audio. The final full public scan again passed all 658 localized lesson responses and 24 material/language/speed WAV samples. Final post-publication account/progress/legacy fingerprints still match the immediate pre-switch snapshot exactly.

## Production completion requested — 2026-11-02 (in progress)

The user explicitly requested completion of all remaining usable features, no mandatory human review, and live deployment plus commit/push. Follow-up excludes Google/Apple login for now and requires local rather than paid external AI. The scope/checklist is PRODUCTION_READINESS.md and D-032. Existing paired runtime remains 9a1f135/127db8f with the v2 native pack; no production change has been made in this continuation yet. Both worktrees were clean at start. Production R2 and Resend credentials are configured; no external AI key or OAuth configuration exists. Secrets were inspected only for presence and were not copied or printed.

Implementation sequence starts with accessible listening and prepared/cached audio, then missing teaching examples, automatic local writing/speech feedback, non-blocking publication, C2/supplemental/offline/reminder flows and production verification. No content will be labelled human-approved; local word recognition will not be misrepresented as pronunciation scoring. New assessment integrations must be bounded and tested, not mocked successes.


## Ready media and complete practice release — 2026-11-03

Production is active at https://lingo.huzstudio.com, release `/opt/lingo-platform/releases/611e557-b34fc47`, runtime backend `lingo-backend:edf3113-amd64` and frontend `lingo-frontend:b34fc47-amd64`. These image revisions are distinct from later deployment/documentation commits. User scope excludes Google/Apple login and paid external AI; mandatory human review is removed, with no claim of expert approval.

Published inventory: 335 lessons, 50 modules, 81 original courses including six initial C2 units, 1,326 vocabulary cards with complete English examples and Turkish/Russian teaching, 4,876 questions (333 separate writing prompts and 179 ready original dictations), 14 supplemental dialogue missions and 69 irregular verbs. Per-language teaching coverage is 719 examples, 1,326 meanings, 1,326 vocabulary examples, 841 dialogue turns, 134 readings and 297 explanations. Supplemental dialogue/verb text is also localized and voiced. Every required current audio binding exists: 18,990 catalogue bindings, 28,120 audited mono MP3s, 916,389,206 audio bytes. All 28,120 R2 objects have verified hash/size metadata under `course-audio/v1/`. The read-only server mirror is `shared/ready-audio/20261103-v1`; the private catalogue is not public. Same-origin media supports immutable browser caching, byte ranges and conditional requests. This does not claim a configured Cloudflare CDN.

Available routes: `/listening`, `/dialogues`, `/verbs`, `/offline`. Listening includes persisted focused practice and server assessment. Harper provides automatic local writing suggestions. A bounded CPU whisper.cpp worker provides private transcription and word comparison, without a pronunciation score. Raw uploads are purged after processing/failure. Offline packages retain operation IDs and pending work across expired sessions, reauthenticate and synchronize without duplicate rewards. Verified opt-in reminders run at 19:00 local time and recheck consent. No learning-path browser model download is needed.

Verification: 77 Rust tests passed with one manual coverage test ignored, four disposable PostgreSQL integration suites and official Turnstile integration passed; 15 Python tests, deterministic expansion/contract checks, all-file audio integrity/duration audits and 670 local localized lesson responses passed. Frontend has 60 passing tests, TypeScript/ESLint and Linux production builds. The actual Linux frontend plus real Rust API/Whisper worker passed ready/slow/native playback, branching assessment, microphone transcription, upload deletion, offline hard reload, expiry/reauthentication/replay, C2 and mobile/desktop checks. Forty fresh documents passed hydration checks. No synthetic account or progress was created in production.

The first activation failed on an unquoted Compose tmpfs list and automatically restored the schema-compatible baseline without restoring the database. The quoted single mount fixed it. The initial backup was restored in a network-isolated temporary database: all 855 original progress/source fingerprints were preserved after the first attempt. The successful retry preserved all 881 immediate pre-switch fingerprints, including immutable legacy versions and writing bodies. Fresh backup: `/opt/lingo-platform/backups/lingo-20261103T000316Z.dump`. Seventeen migrations are active. Compatible rollback remains `/opt/lingo-platform/releases/rollback-9a1f135-127db8f-17`; never use an older migration binary or restore production data to roll back this release. Shared provider configuration checksum is unchanged. Other applications and host TLS are untouched.

Public production smoke passed verified HTTPS, frontend/API readiness, both locale schemas, 335 lessons/six C2 units, ready dictation media without answer leakage, private/admin denial and dummy Turnstile rejection. The full final live audit passed all 670 localized lesson responses and 24 downloaded native MP3 samples. New page routes and license notices return 200. Live MP3 checks passed 206 ranges, immutable/ETag headers and 304 conditional responses. The production host separately transcribed known public course audio using the pinned local model in an isolated container; no learner data was used. Backend, frontend and both workers have zero restarts/OOMs after activation. Only this app's Nginx body limit was raised from 1 MiB to 5 MiB to accommodate the bounded base64 speech payload; nginx configuration test and reload passed.

Build-cache correction: SQLx embeds migrations, so `backend/build.rs` now declares the migrations directory as a Cargo rebuild dependency and Docker copies that script. `cargo check --locked` passed. The deployed EDF image and compatible rollback were independently tested against schema 17; this subsequent build-system correction changes no API/runtime behavior.

Limits: C2 currently has six initial units; translations/audio are automatic/authored drafts, not expert-certified. Writing feedback does not certify semantic task completion/CEFR. Speech comparison is not a pronunciation assessment. Real Safari/iOS and low-memory-device verification has not been executed. Personal/non-commercial model scope and notices remain documented in LOCAL_MEDIA.md. Human review is not a deployment gate. Push is authorized for both agent branches; main remains unmerged.
