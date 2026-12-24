# Frontend/backend integration checklist

Reviewed directly from `origin/agents/frontend` (PR #2), including `docs/FRONTEND_STATUS.md` and `frontend/src/lib/api/{http,types,client}.ts`. No frontend files changed. The initial gap inventory below is retained as a backend endpoint map. At the latest reviewed frontend revision `1812f677efb96cfe7b9afafd7f97982f54a9c403`, the frontend owner has integrated these routes and reports 32 e2e passes plus one listening skip. Historical “pending” entries below describe the earlier review, not the latest frontend state. Independent verification for this continuation is recorded at the end; it does not certify every frontend feature.

| Frontend gap | Actual backend / endpoint | Verification / dependency |
| --- | --- | --- |
| Onboarding inferred per device | `POST /onboarding/complete`, `User.onboarded` persisted explicitly | PostgreSQL account regression; frontend must consume server flag |
| Name/roles/creation date absent | registration optional `display_name`, `PATCH /profile`, User role/roles/created_at | Role assignment is never accepted from profile; existing admin routes enforce role server-side |
| Device preferences | `PATCH /preferences` theme/sound/reduced_motion/slow_audio/reminders; existing PUT remains compatible | Persistence, validation, CSRF and isolation regression; reminders is preference only, no scheduled notifications |
| Modules/explanations missing | Already implemented: Curriculum.modules, Lesson.teaching, explicit `?locale=tr|ru` | Adapter currently ignores fields and locale query; no backend prerequisite locks claimed |
| Audio/skip missing | `Question.audio`, assessment_mode; POST `/lesson-sessions/{id}/skip` | All 24 MP3 metadata inspected; zero verified semantic mappings/URLs. Skip persistence/isolation/zero credit/completion tested. Human audio review and R2 still pending |
| Placement/review/vocabulary | `/placement/sessions`, `/review/sessions`, `/vocabulary`, `/vocabulary/sessions`, `/practice-sessions/{id}` with answers/complete | All three modes exercised with retries/isolation/persistence. Diagnostic placement only; practice XP=0. Frontend route integration remains pending |
| Reports | POST/GET `/reports`; admin list and PATCH resolution | Idempotency, private listing, roles and resolution tested; no key modification |
| Administration | GET `/admin/lessons`, `/admin/reports`, PATCH `/admin/reports/{id}`; correction drafts/publication remain | Existing and new role/isolation tests; adapter must enable only for server roles |
| Account deletion | DELETE `/account` with password and CSRF; durable cleanup worker | Revocation/private state removal and missing-R2 pending behavior tested; real object cleanup awaits credentials |
| Resume/answers | Session now includes pinned questions, prior feedback and skipped IDs; completion includes mistakes/unassessed counts | Persistence/version tests pass; adapter must consume session payload and stop loading latest version |
| Result history / streak extension | Completion now persists/returns mistakes; `/progress` returns current calendar/streak | Accuracy for a completed session is in its completion payload; aggregate per-lesson history and explicit streak-extension event remain unavailable. No such UI claim is marked verified |
| Session abandon | Not implemented; active lesson sessions remain resumable | Frontend's current no-op remains a documented limitation; no data is deleted silently |
| Guidance | Already localized to Turkish/Russian | Adapter intentionally substitutes its own guidance label |
| Docker frontend | Dockerfile/proxy exist on frontend branch | Linux build failed at npm ci: TS 6.0.3 vs openapi-typescript 7.13.0 peer ^5.x. Frontend owner must fix dependencies/lockfile; Caddy smoke not reached |

Provider-backed registration/email/R2 staging checks remain blocked by credentials. Local integration tests use synthetic users/sessions and do not bypass production challenge validation.

## Reproduction and exact test evidence

All persistence/authorization cases are in `backend/tests/learning_flow.rs::real_lesson_isolation_retries_and_persistence`, using a fresh schema in a disposable database. Run:

```sh
TEST_API_TRACE_PATH=/tmp/lingo-integration-trace.json TEST_DATABASE_URL=postgres://macbook@127.0.0.1:55432/lingo_backend_test cargo test --locked --manifest-path backend/Cargo.toml -- --include-ignored
uv run --with jsonschema python scripts/check_integration_trace.py /tmp/lingo-integration-trace.json
```

The latest run passes 20 unit tests plus the PostgreSQL and live official-key suites and validates 273 response bodies against their actual operations. No request password or cookie is written to the optional trace. Local synthetic sessions are created in tests only; production Turnstile is never bypassed.

Frontend mapping actions (owned by frontend agent): use `User.onboarded/display_name/roles/created_at/placement`; map preference wire names `theme/sound/reduced_motion/slow_audio/reminders/goal`; call explicit onboarding completion; use `?locale` and pin `locale` on session starts; consume `Session.questions/answers/skipped_question_ids` instead of fetching latest lesson keys; map practice modes including vocabulary; enable corresponding capabilities only after endpoint integration; supply content version and operation UUID for issue reports; show deletion cleanup state; treat skip as unscored, not correct. Modules, teaching material and localized guidance already exist and should replace adapter fallbacks. Prerequisite locks, session abandon, validated CEFR certification and writing/pronunciation scoring are not implemented.

Account cleanup first revokes sessions and deletes private learning/submission data. Pending media work waits six minutes for upload tickets to expire, then the worker retries R2 deletion before removing the pseudonymized account row. Published shared content survives with nullable attribution. Existing one-minute media download URLs expire naturally; off-server encrypted backups follow the operator's separate retention policy. Missing credentials retain pending work and never report provider deletion success.

## Linux result and frontend-owned blocker

[Run 41307546015](https://github.com/berkayhuz/lingo/actions/runs/41307546015), backend revision `a442d7f`: every backend check passed, including ten migrations, 273 schema-validated responses, source/audio parity, backend image, Compose restart persistence, backup and isolated restore. Overall CI is red because unchanged frontend revision `509de072927c36e944d628bb6a6c5d4916d30073` fails `npm ci` in Dockerfile line 5: installed TypeScript 6.0.3 does not satisfy openapi-typescript 7.13.0's `^5.x` peer. The package overrides entry did not suppress that error. No force flag, dependency rewrite or Dockerfile edit was applied. Resolve this in `agents/frontend`, then update the smoke script's pinned revision and rerun. Full web routing and authenticated UI flows are still unverified.

## Turnstile and listening continuation — latest evidence

| Reported gap | Configuration / endpoint | Regression evidence / remaining dependency |
| --- | --- | --- |
| Official dummy response has `example.com` and no action | Explicit `TURNSTILE_MODE=official-test`, official secret, `TURNSTILE_EXPECTED_HOSTNAME=example.com`, loopback origin | Reproduced against live Siteverify after reading official documentation. Real API registration/login pass. Strict mode still requires host/action; production rejects test modes/keys. |
| Registration next requires unavailable Resend | Explicit `EMAIL_DELIVERY_MODE=outbox`, no Resend settings | Actual password hashing, users, cookies and queued jobs tested; browser asserts email is unverified and `outbox_not_sent`. No delivery claimed. Production rejects outbox. |
| Missing/failed/expired/reused challenge | `/auth/register`, `/auth/login`, fixed HTTPS Siteverify | Missing/empty/malformed denied; official fail/spent secrets denied; `timeout-or-duplicate` rejected. Always-pass dummy reuse is Cloudflare's intentional test behavior, not real replay verification. |
| Configuration errors | Startup validation | Unknown modes/environment, test key in strict mode, wrong host, non-loopback origin, mixed Resend/outbox and production test settings fail clearly. |
| Listening button cannot appear with zero real audio mappings | Gated synthetic `/lessons/__test_listening__`, `/test-fixtures/listening.wav`; actual `/lesson-sessions/{id}/skip` | Existing frontend at desktop/mobile sends real skip/completion; zero XP and no listening credit. Flag off hides all fixture access; fixture never appears in curriculum. No real audio integration claimed. |
| Earlier npm/Docker blocker | Latest unchanged frontend Dockerfile at `1812f6…` | Resolved upstream; image builds and browser registration/login/skip work through Caddy. Earlier Linux failure remains historical evidence only. |

Run `scripts/check_turnstile_e2e.sh`; exact public test configuration and limits are in [TESTING_AUTH.md](TESTING_AUTH.md). The script is also wired into backend CI. Real customer-key expiry/replay, Resend delivery and R2 operations remain staging dependencies. Original audio coverage remains zero verified mappings; source transcripts/segments still require human review. C2 remains an expansion target, not imported content.

## Authorized production publication

Published lingo.huzstudio.com with backend 102c498/frontend 20fda4c in an isolated Compose project; see [PRODUCTION.md](PRODUCTION.md) and the actual result in STATUS.md. User completed live UI registration/login. Verified account state and signed Resend delivery events confirm real email verification/delivery; dummy tokens and test-media routes remain rejected. Real R2 object operations passed on both buckets using synthetic data, but browser preflight is currently 403 and public-domain privacy settings cannot be checked with object-only permissions. Exact-origin CORS/private access confirmation and authenticated browser media flows remain pending. No curriculum audio coverage is promoted to verified by these infrastructure checks. Off-server backups and external alerts remain separate setup tasks.

R2 follow-up: exact-origin preflight now passes (204) for both configured buckets and foreign origins are rejected (403); user confirms public development/custom-domain access disabled. The earlier CORS blocker is resolved. Full authenticated upload/finalize/download/delete through an eventual frontend media flow remains unverified; current frontend has no media-upload adapter. This does not affect normal lesson/account usage or establish curriculum audio coverage.

## Original-course expansion integration (contract 0.4.0)

| Capability | Endpoint / persistence | Verification and remaining boundary |
| --- | --- | --- |
| 75 original bilingual A1–C1 lessons, provenance and contextual dictionary lookups | Existing curriculum/lesson routes; explicit immutable `import-expansion`; optional teaching metadata | 75 lesson/825 activity parity, canonical/distractor checks in both locales, repeat imports and legacy-hash preservation passed. Independent human language/content review remains pending; dictionary links are lookup aids. |
| Private writing and human feedback | POST/GET `/writing-submissions`, GET `/{id}`, staff queue/review | Owner isolation, immutable retry, independent reviewer, private-data deletion and zero XP/completion effects passed in PostgreSQL; 91 new actual response schemas checked. No automated writing/CEFR/pronunciation score. |
| Genuinely new lessons | `/admin/new-lessons`, `/{id}`, `/{id}/publish` | Persisted private drafts, bilingual substantive validation, HTTPS references, independent admin publication, role enforcement, replay/conflicts and account cleanup passed. No invented expert/audio verification. |
| Mistake-focused recommendations | GET `/learning-insights` | Latest remaining mistakes only, per-user isolation, later correct response removes recommendation; no proficiency score/reward mutation. |
| Reading and dialogue rehearsal | Existing public teaching/question text | Original reading is text, dialogue hide/reveal is self-practice. Real recorded listening remains pending: zero verified audio mappings, 179 media-dependent dictations. |

Frontend implementation/evidence is maintained on agents/frontend in FRONTEND_STATUS.md. The pre-expansion production image remains unchanged until a separately recorded paired publication. C2 is not available.

Latest paired frontend runtime 58d7f0c passed 43/43 production-Docker browser tests twice; the final suite is now rerunning against backend a8986ea's revision-aware public catalog cache. Separate backend Docker/browser recovery check at 0b452d4 passed actual official-key registration/login and synthetic skip at 1280/393 px, PostgreSQL/backend restart and isolated restore of **329 lessons, two API/browser-registered users and 12 migrations**. The cache-only follow-up has full PostgreSQL publication/locale regression coverage; latest paired browser/recovery evidence follows in STATUS.md. These are disposable local tests, not new production publication or real audio verification.

Final pair **a8986ea / 58d7f0c**: **43/43 production-Docker tests passed in 3.6 minutes**, no skips. New backend restart and isolated restore recovered **329 / 4,810 / 12** (lessons / activities / migrations); final 20-client/3,000-read scenario had zero errors and 41.96 ms p95. Current Linux run remains pending, linked in the latest STATUS.md snapshot. All new features are implemented in the branches; this continuation did not update the existing 254-lesson live release. Human content/translation/audio review and a separately authorized paired publication remain next steps.

Remote validation resolved: Linux run https://github.com/berkayhuz/lingo/actions/runs/41328756373 passed every step at backend delivery revision 0f0561b, including expanded migrations/recovery and official-key browser checks with frontend 58d7f0c. The full 43-test paired frontend suite remains separately recorded local evidence. No new live release or merge.
