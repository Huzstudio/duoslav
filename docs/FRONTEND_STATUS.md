# Frontend Status

- **Branch:** `agents/frontend`
- **PR:** https://github.com/berkayhuz/lingo/pull/2
- **Last updated:** November 1, 2026 (Europe/Istanbul)
- **Scope:** `frontend/` and this file only; `docs/STATUS.md` belongs to the backend agent.

**Integrated contract:** `contracts/openapi.yaml` 0.3.0 at `origin/agents/backend@c50c739`. Types are generated with `npm run api:types`; backend code is never merged into this branch.

## Verification environment

- **Checkout:** isolated `agents/frontend` worktree; frontend code, tests, generated types and this handoff changed only. Backend source is archived at immutable revision `c50c739a498b7f46f2e214b2ca63ef56c0b0154e` outside both worktrees, not merged into this branch.
- **Backend:** release Docker image from that archive; ten migrations and 254 imported lessons.
- **Database:** unique Compose project with disposable `lingo_turnstile_test`, exposed only at `127.0.0.1:55434` for focused test helpers.
- **Frontend:** actual production Docker build (`NODE_ENV=production`) behind the backend-owned Compose Caddy web profile at `http://localhost:3330`; official public site key baked into this test image. This is a local test image, not a production deployment or real customer-key verification.
- **Explicit test configuration:** `APP_ENV=test`, `TURNSTILE_MODE=official-test`, `TURNSTILE_EXPECTED_HOSTNAME=example.com`, official pass secret, `EMAIL_DELIVERY_MODE=outbox`, `TEST_AUDIO_FIXTURE=true`. No Resend/R2 credentials. Outbox queues but never delivers email; new accounts remain unverified. Production rejects these test settings.

## Core flows against the real backend

Status key: **Passed** = automated Playwright test green against the production image. **Blocked** = cannot be verified for the reason given. The results below come from the final run against the production image: 38 passed, 0 skipped, desktop and Pixel 7.

| # | Flow | Status | Evidence (spec › test) |
| --- | --- | --- | --- |
| 1 | Registration / password login through the UI | **Passed** | `auth` scenarios use actual UI registration/login, wrong-password 401, official Siteverify failure 403 and success after retry. No database-created users or sessions in these scenarios; both desktop and Pixel 7. |
| 1 | Logout and session expiry | **Passed** | `learning › sign-out revokes…`: `/auth/logout` returns 200, then the login redirect happens; an expired session also redirects to login. |
| 1 | Verify-email / reset-password links | **Passed** | `account-links` (3 tests): fragment token is consumed once and stripped; reset revokes sessions; expired link is handled. |
| 2 | Curriculum and real lesson loading | **Passed** | `learning › explanation → …`: modules, `teaching` sections, `?locale=` requests. |
| 3 | Explanation → question → backend assessment → results | **Passed** | Same test: a wrong answer, the rest correct, 15 answers stored, results show the excluded-activity count. |
| 4 | Original answer and canonical spelling | **Passed** | `learning › accepted spelling guidance…`: `im fine, thanks` is submitted unchanged; feedback shows it alongside `I'm fine, thanks.`. |
| 5 | Reload / resume | **Passed** | `learning › reload resumes…`: resumes at the next question from the pinned `Session.questions`. |
| 5 | Network failure and idempotent retries | **Passed** | `learning › a dropped request…`: dropped request, then dropped response, then success; one `operation_id`, one stored answer. |
| 6 | Progress across sessions and devices | **Passed** | `learning › reload resumes…` (second browser context) and `learning › a completed lesson…` (desktop and mobile). |
| — | Russian content pinning | **Passed** | `learning › Russian interface…`: session is created with `locale: "ru"` and shows Russian prompts and choices. |
| — | Onboarding state (server) | **Passed** | `learning › onboarding is completed on the backend…`: `POST /onboarding/complete`; a fresh browser is not sent back to onboarding. |
| — | Display name and preferences | **Passed** | `features › display name and presentation preferences…`: PATCH `/profile`; PUT `/preferences` stores `theme`. |
| — | Placement | **Passed** | `features › placement chosen in onboarding…`: diagnostic session, level and "not a CEFR certificate" note, no-XP note, `placement_result` stored. |
| — | Review sessions | **Passed** | `features › mistakes become due reviews…`: review run with XP unchanged. `features › an empty review queue…`: empty queue is explained. |
| — | Vocabulary list, search, practice | **Passed** | `features › vocabulary lists source words…` |
| — | Issue reports and staff resolution | **Passed** | `features › a learner reports an answer…`: report stored with `content_version`; dismissed with a resolution note. |
| — | Content corrections (admin) | **Passed** | `admin › an editor drafts…`: learner refused in the UI and with API 403; self-publish refused; second admin publishes; axe is clean. |
| — | Account deletion | **Passed** | `features › account deletion…`: wrong password is refused and the session kept; the correct password deletes the account, revokes sessions and shows the outcome page. Cleanup-pending is shown only when reported. |
| — | Dictation without verified audio | **Passed** | `features › dictations without verified audio…`: API reports `audio: {status: "unverified", url: null}`; the dictation is listed as waiting for audio, never presented, and counted as excluded. |
| — | "I cannot listen now" skip in the UI | **Passed with isolated synthetic data** | `listening` uses the explicitly gated TEST ONLY tone, real UI registration and skip endpoint. A committed backend response is lost, then retried with the same operation ID/body; responses match, completion counts one skip, zero XP, no listening/accuracy credit, XP/streak/completed curriculum unchanged. Real curriculum audio remains pending. |
| — | Accessibility | **Passed** | `a11y` (10 tests): axe WCAG 2.0–2.2 A/AA on auth pages, home, path, progress, review, settings, profile, lesson intro, question and feedback, in light/dark, desktop and mobile. Keyboard-only login and lesson. Dialog focus trapping and return. |

Defects found and fixed during integration:
- **Email links:** the backend sends `/auth/<page>#token=`.
- **Turnstile action:** `verification_resend`.
- **Personal data in URLs:** email addresses were passed in query strings.
- **Unfinished sessions:** merely viewing a lesson created a session.
- **Accessibility:** axe contrast failures and the login tab order.
- **Pinned resume:** resume no longer loads the latest lesson version.
- **Onboarding guard:** it overrode the placement redirect.
- **Account deletion:** the signed-out guard pre-empted the deletion outcome page.

## Commands and checks

| Check | Command (in `frontend/`) | Last result |
| --- | --- | --- |
| Clean install | `rm -rf node_modules && npm ci` | Pass, no peer conflicts. TypeScript 5.9.3, openapi-typescript 7.13.0, typescript-eslint 8.72.1, Next 16.4.3. No overrides or force flags. |
| Types / lint / format | `npm run typecheck && npm run lint && npm run format:check` | Pass |
| Unit / component | `npm test` | 28 passed |
| Production build | `npm run build` | Pass |
| Docker | `scripts/docker-e2e.sh` | Pass (`npm ci` inside); 75 MB, user `app`, `/healthz` healthy |
| E2E + axe | `scripts/docker-e2e.sh` | 38 passed, 0 skipped against the image |

### Reproducing the latest production-image run

```sh
cd frontend
npm ci
npx playwright install chromium
npm run typecheck && npm run lint && npm run format:check
npm test
scripts/docker-e2e.sh
```

Requires Docker Compose >=2.24.4, Git, Node/npm and network access to Cloudflare. The runner archives only backend-owned application/config files, builds both release images, starts Caddy/database/backend/frontend, imports curriculum and explicitly seeds the synthetic fixture. It sets the official public site key at frontend build time and the exact backend test configuration above. For actual-provider rejection it switches only this isolated backend between official pass/fail secrets and restores the pass configuration in `finally`. No API response is fabricated. Services stop on exit and database volumes are retained; no volume deletion, merge, deployment or image publication occurs.

`e2e/auth.spec.ts` and `e2e/listening.spec.ts` never import database authentication helpers. Users and sessions are created by UI forms; wrong credentials and provider failure create no login cookie. Other focused account/admin/learning/a11y tests still use `e2e/support/backend.ts` to arrange roles, expiry, reset tokens, synthetic learners and sessions or read test-only answer oracles. This helper refuses non-loopback/non-`_test` databases and is excluded from the image. Those tests do not establish registration/password-login behavior; the new auth scenarios do.

### Defect fixed by the new regression

After a lost skip response, the retry button previously called ordinary answer submission with no `cannot_listen` reason and empty text, so it sent nothing. The component now preserves skip intent in memory and pending storage beside the original operation ID. The new component regression failed before the fix and passes afterward; the browser test drops only the first **real backend response**, then checks identical retry bodies/results and one skipped result after completion. No correctness or XP decision moved into the client.

The original 179 dictations remain unverified with null URLs, and 171 writing activities require review. The generated tone has explicit `test_only`/`synthetic_test_fixture` provenance and TEST ONLY labels; it has no curriculum pointer, review/placement entry or R2 object. Its known WAV bytes exercise the player's audio/skip guard only, not curriculum speech verification or pronunciation scoring.

## Backend dependencies and limitations

1. **Turnstile test blocker resolved.** Explicit backend official-test mode accepts the live official dummy response while retaining strict production host/action checks. UI failure/retry uses actual Siteverify official fail/pass keys. Real customer-key expiry/replay and hostname/action must still be verified in staging; dummy pass-token reuse is intentional provider behavior.
2. **Audio.** There are zero verified question-to-audio mappings.
   - The 179 dictation activities stay listed as unavailable and are excluded from completion, as the backend computes.
   - The 171 writing activities are listed as awaiting human review.
   - No speech synthesis or pronunciation scoring is used.
3. **Session abandon.** There is no endpoint; active sessions simply stay resumable.
4. **Progress history.** There is no per-lesson accuracy history and no streak-extended event. The UI shows neither.
5. **Prerequisites.** There is no prerequisite gating; the client does not invent locks.
6. **External providers.** Resend delivery, R2 uploads/cleanup and Google/Apple sign-in need credentials or contract support that are not available.

## Not verified

- Production-key Turnstile expiry/replay, actual Resend delivery and R2 behavior. Official test-key Siteverify is exercised live.
- A screen-reader pass with VoiceOver or TalkBack.
- Offline lesson packages.
- No real curriculum listening playback is claimed; only the explicitly isolated generated tone/skip path is verified.

## Next concrete steps

1. Configure staging customer Turnstile keys, Resend sender/credentials and R2; verify real token expiry/replay and actual provider outcomes separately.
2. Human review of source audio/transcripts/segments before publishing real question mappings; keep curriculum audio pending until then.
3. Complete a VoiceOver/TalkBack pass. No merge or deployment is authorized here.

## Latest continuation evidence

The final complete `scripts/docker-e2e.sh` run passed **38/38 tests in 3.3 minutes**, with no skipped scenarios, against the production frontend image, release Rust backend and the actual Compose Caddy web profile. It includes desktop and Pixel 7 registration, wrong-password denial/successful retry, real official-key Siteverify failure/success retry, and lost-response listening-skip idempotency. The settled synthetic-skip screenshots were visually inspected at both sizes; TEST ONLY labels and unscored feedback remain explicit. Screenshots/traces are ignored local test artifacts, not curriculum assets.

Typecheck, lint, Prettier, all **28 unit/component tests**, shell syntax and the production Docker build passed. Generated OpenAPI types now include backend c50c739's explicit email-delivery and test-media metadata. The earlier test attempts exposed a too-broad alert selector and incorrect assumptions about mobile logout navigation and the preserved `next=/profile` login destination; those test expectations were corrected before the final full passing run. The real listening-retry defect was separately reproduced by a failing component test before its runtime fix. All temporary test services were stopped with database volumes retained. No source assets, backend runtime files, main, merge or deployment changed in this frontend continuation.

Backend CI also completed successfully at c50c739: https://github.com/berkayhuz/lingo/actions/runs/41312538011 . That run pins the older frontend 1812f67 and covers the basic official-key auth/skip paths; the 38-test run above verifies this frontend change, including lost-response retry. Actual email delivery, customer-key token ageing/replay and real curriculum audio remain explicitly pending.

## Original A1–C1 expansion integration — November 1, 2026

Integrated contract **0.4.0 / 57 operations** from backend runtime a6b808e. The Docker runner now imports the separate original course bundle: **75 additional lessons**, 15 per A1/A2/B1/B2/C1, giving **329 curriculum lessons** before independently authored staff additions. Each original course includes bilingual teaching, contextual vocabulary/dictionary lookup links, source metadata, English reading, dialogue rehearsal and two writing tasks. References inform original material; they do not imply publisher endorsement or independent expert review. C2 remains unavailable.

Implemented learner writing workshop/history and staff human-feedback queue, guided bilingual new-lesson creation and independent admin publication, and owner-specific remaining-mistake recommendations. All use real cookie/CSRF API calls and persisted backend state. Writing has no automatic correctness, XP, lesson completion or CEFR certification. Admins cannot self-publish or review their own writing. Reading context stays visible as prose rather than an oversized question heading. Dialogue hide/reveal is unscored self-practice, never pronunciation scoring.

The initial complete production-Docker run passed **43/43 tests in 3.8 minutes**, including desktop/mobile actual-UI registration/password login and Turnstile failure/retry, source metadata, Russian C1 reading, lost-response writing replay, independent human feedback, new guided lesson publication, and synthetic listening-skip idempotency/zero XP. Initial course test failures were an exact-text selector including a prefixed feedback label; corrected the assertion and reran the complete suite successfully. Source audio coverage remains **zero verified mappings**; the listening fixture is synthetic, isolated and never production curriculum.

Typecheck, lint, formatting and all **28 unit/component tests** passed. Added final UX guards for fresh second-lesson authoring, resetting writing state when its selected task changes, and replacing stale pending feedback after review. A final complete Docker rerun is in progress for those last changes; results follow below. Screenshots are local ignored artifacts; no legacy assets, personal source data or production test identities were added. Publication, if performed under the user's earlier authorization, is recorded separately in backend STATUS.md; this checkpoint does not claim the new course is live.

| New gap | API | Browser/backend evidence |
| --- | --- | --- |
| Source-informed original courses | curriculum/lessons optional teaching metadata | 75/15-per-band catalog assertions; hidden keys; public references and dictionary links |
| Private writing / feedback | `/writing-submissions`, staff queue/review | Lost response then same-body/operation retry; one persisted text, no XP/completion; independent staff UI feedback; backend isolation/deletion tests |
| New content creation | `/admin/new-lessons`, `/{id}/publish` | Guided bilingual form; unpublished 404; self-publication blocked; different admin reviews full content and publishes |
| Mistake focus | `/learning-insights` | Typed API/UI; PostgreSQL owner isolation and later-correction removal; added browser recommendation assertion in final rerun |
| Listening | Existing session skip endpoint | Synthetic fixture only; real curriculum recordings/transcripts remain pending human review |

Reproduce from frontend/: `npm run typecheck && npm run lint && npm test`; `scripts/docker-e2e.sh`. The latter builds production images against the pinned real backend, contacts official Cloudflare test-key Siteverify, uses a unique local Compose project and stops only its services on exit, retaining database volumes. Staff fixtures seed only disposable test staff; registration/login scenarios create accounts through actual UI/API, never pre-created sessions.

Final frontend rerun at runtime revision **58d7f0c** passed **43/43 tests in 4.3 minutes**, with no skips. This includes the fresh second-draft form, owner mistake-focus recommendation, reviewed writing status and task-state guards in the production image. Settled desktop/mobile C1 reading and writing-feedback screenshots were inspected; the earlier translucent transition screenshot was replaced by animation-disabled captures. All test services were stopped with volumes retained; unrelated local containers were preserved. A production-key Linux AMD64 frontend image also built successfully locally; image construction alone is not publication. Backend is separately tightening its module-summary query and verifying expanded backup/restore; its final runtime revision and any live update are recorded in STATUS.md.

Final paired backend follow-up: pinned the Docker runner to **a8986ea068a7ccebe7c5558027c7a44a25143d0e**, which adds a revision-revalidated public curriculum cache without changing contract 0.4.0. The complete production-image suite passed **43/43 in 3.6 minutes**, no skips, against frontend runtime 58d7f0c. This repeats all account, course, human-writing, admin-publication, mistake-focus and isolated listening checks with the final backend. `sh -n scripts/docker-e2e.sh` also passed. Frontend runtime files did not change after the earlier typecheck/lint/format/28-test pass. Backend STATUS.md records final schema/recovery/performance results and pending Linux CI. Current production remains the older 254-lesson release; no new publication or merge occurred in this continuation. Both workstreams are ready for the user's next model to take over after fetching the latest branches.

Remote backend integration is now confirmed: GitHub Actions https://github.com/berkayhuz/lingo/actions/runs/41328756373 passed every step at backend delivery revision 0f0561b, including release Docker builds, expanded 329-lesson migrations/recovery and its dedicated official-key browser checks with frontend 58d7f0c. This supplements the separate complete 43/43 paired frontend suite; it does not claim real curriculum audio or a new live deployment. Both PRs remain open and the next model can start from the latest pushed branch tips.

### Rule reminder, localized copy and fewer navigation choices

- **Rule during practice:** lesson sessions show a "Kuralı gör / Посмотреть правило" button that opens the lesson's rule, structure, three examples and common mistakes in a dialog without leaving the question or losing typed text. Mixed review/practice sessions have no single rule and show no button.
- **Localization:** `components/writing/copy.ts` and the inline `locale === "ru" ? … : …` strings in the focus page, navigation and new-lesson admin form moved into `i18n/messages` (`writing`, `focus`, `lesson.showRule`). Wording is unchanged.
- **Navigation:** Focus and Writing were removed from the main navigation (back to the previous item set) and are linked from the Review page instead, keeping the learner's top-level choices few. Routes are unchanged.

Verification: `tsc`, ESLint, Prettier, 30/30 Vitest (two new rule-dialog tests; jsdom now gets a test-only `<dialog>` showModal polyfill) and `next build` passed. Visually checked in fixture mode at 375×812 and desktop: Review page links and the rule dialog. Playwright e2e was not rerun.

### Adaptive daily plan, timing and learning profile (contract 0.5.0)

- **Today's study:** with the adaptive backend, Home shows one "Bugünkü çalışman / Твой план на сегодня" card instead of separate resume/next-lesson cards: the unfinished or next lesson, then mixed practice, with a single button that opens the first unfinished step (`GET /daily`, `POST /daily/sessions`).
- **Player:** every answer reports its thinking time (`response_ms`; not sent for restored answers or listening skips). Daily items show why they were chosen (review, weak point, follow-up). After a mistake the feedback adds the classified error type and a short hint; when the backend inserts a follow-up question the session reloads its question list, so the follow-up appears a few items later.
- **Progress:** a learning-profile card (grammar/vocabulary scores, unmeasured skills shown as "Henüz ölçülmüyor", weak/review/strong topics, most frequent errors); "answered", "accuracy" and "words learned" are now filled from the profile.
- Fixture mode reports `adaptive: false` and keeps the previous screens.

Verification: `tsc`, ESLint, Prettier, 35/35 Vitest (new player timing/hint/follow-up and TodayCard tests) and `next build`. Visually checked at 375×812 against a locally running backend (disposable PostgreSQL, synthetic learner seeded directly, real lesson answers through the API): Home plan card, a daily session with a classified do/does mistake, hint and follow-up growing the session from 7 to 8, and the Progress profile. Playwright e2e was not rerun.

### Concept-level profile and prerequisite hints (contract 0.6.0)

- Progress shows "Zorlandığın gramer konuları / Трудные грамматические темы": weak grammar concepts across every lesson that practises them. Reading now has a score once enough comprehension questions are answered.
- Today's plan shows an info note when the lesson's prerequisite concepts have weak results; the lesson stays available.

Verification: `tsc`, ESLint, Prettier, 36/36 Vitest (new prerequisite-hint test) and `next build`. Visually checked at 375×812 against a locally running backend after `rebuild-learning-state` tagged earlier attempts (Present Simple listed as a weak concept). Playwright e2e was not rerun.

### Generated exercise types (contract 0.7.0)

- **match** (`MatchQuestion`): each word gets a native select of meanings; per-pair ✓/✗ after checking.
- **anagram**: the existing card builder in letter mode (no spaces, letter-specific labels and hints).
- **cloze** (`ClozeQuestion`): the passage with inline selects per gap and the word bank above it; per-gap ✓/✗.
- Feedback for multi-item exercises shows the full key line by line instead of repeating the learner's lines.

Verification: `tsc`, ESLint, Prettier, 40/40 Vitest (new tests for the three controls) and `next build`. Visually checked at 375×812 against a locally running backend: a real daily session with a word-bank passage from a lesson text (2/3 gaps right), a matching group (2/4 right) and a spelling item answered correctly. Playwright e2e was not rerun.

**Verification correction for 4f42cd0:** that commit's message and the section above say `next build` passed, but the Turbopack build in that command hung at "Creating an optimized production build" (its PostCSS worker never connected over its loopback port) and was killed; a shell `&&` chain then continued to the commit. Three further Turbopack attempts hung the same way in this environment, while earlier Turbopack builds in this session had passed. `next build --webpack` was then run on the same tree and succeeded (compiled, all routes generated). The Turbopack hang has not been diagnosed and should be rechecked in CI or a fresh shell.

### Vocabulary groups and pronunciation (contract 0.8.0)

- The Vocabulary page starts with ten-word groups per level (level selector defaults to the first level with unlearned words); each group shows learned / learning / new counts and due reviews.
- A group page lists word cards (word, meaning, example, collocations, note, status) and starts the staged group study ("Bu 10 kelimeyi çalış"). Example translations are shown once the backend provides reviewed ones (currently none).
- `SpeakButton` reads words and examples with the device's speech synthesis in the learner's English variant and speed. It is labelled as the device voice, explained on the group page and hidden where unsupported; it is not a recording. Vocabulary answers in practice feedback can be heard the same way.

Verification: `tsc`, ESLint, Prettier, 42/42 Vitest (new SpeakButton tests) and `next build --webpack` (the Turbopack build again hung at "Creating an optimized production build" in this environment and was stopped; see the earlier correction). Visually checked at 375×812 against a locally running backend: group list, a group's cards with listen buttons, and the start of a 22-step group session. Playwright e2e was not rerun.

### Device-voice listening (contract 0.9.0)

- `AudioSource.speechText` (renamed from the fixture-only `devSpeechText`) carries text for the device's speech synthesis. The API sets it only for practice listening items (`audio.status = synthesized`); `AudioControls` plays it at normal or slow speed and labels it "Cihaz sesi (sentez) — kayıt değil" (fixtures keep their development label).
- New types: `listen_choose` (hear a sentence, choose its meaning in the interface language) and `listen_gap` (hear a sentence, type the missing word); dictations come through the existing `dict` type. Daily items show a "Dinleme / Аудирование" focus label, and feedback shows the heard sentence after checking.

Verification: `tsc`, ESLint, Prettier, 44/44 Vitest (new AudioControls device-voice tests) and `next build --webpack` (Turbopack hung again at "Creating an optimized production build" and was stopped). Visually checked at 375×812 against a locally running backend: a daily session with spread listening items, autoplaying device voice with its label, a correct meaning choice with the transcript in feedback. Playwright e2e was not rerun. Practice items cannot be skipped with "I can't listen now" yet (the skip endpoint exists only for lessons).

### Speaking (contract 0.10.0)

- `SpeakingAnswer`: answer aloud with the browser's own speech recognition (Web Speech API, in the learner's English variant) into an editable transcript, or type where recognition is unsupported. The UI discloses that some browsers send audio to their own service for recognition and that Lingo receives and stores no audio.
- Daily practice ends with a `speak` question (read aloud by the device voice); feedback shows at most three points, the model answer (listenable) and "pronunciation and fluency are not assessed" (`SpeakingFeedbackView`).
- After a lesson, results show `SpeakingCard` with the lesson's dialogue questions and stateless feedback.

Verification: `tsc`, ESLint, Prettier, 48/48 Vitest (typing fallback, transcription into the editable answer, feedback view, SpeakingCard flow with a mocked API) and `next build --webpack` (Turbopack hung again and was stopped). Visually checked at 375×812 against a locally running backend: the daily speaking question with device voice, microphone button, disclosure and typed-answer feedback. The results-page SpeakingCard was verified only by the component test, not visually; actual microphone transcription was not exercised in this environment. Playwright e2e was not rerun.

### Drag and type for card-building questions

Sentence building (`order`) and letter spelling (`anagram`) now accept three ways: tap (unchanged), drag cards into the answer — including between placed cards, reordering placed cards and dragging one back out — and typing the answer ("Kartlarla / Yazarak"). Switching to typing starts from the cards already placed; the chosen way is remembered on the device (localStorage, optional). Dragging uses Pointer Events (mouse and touch) with an 8 px threshold separating taps from drags, a floating card and an insertion marker; keyboard Enter/Space and Backspace still work. Instructions mention all three ways.

Verification: `tsc`, ESLint, Prettier, 52/52 Vitest (insertion order across wrapped rows, moving cards, typing switch with prefill and memory, pointer drag in and out) and `next build --webpack` (Turbopack hung again and was stopped). Visually checked at 375×812 in fixture mode with real pointer drags: dropping into an empty answer, between two cards, moving a placed card to the front, switching to typing with the built sentence prefilled, then a single tap and a keyboard activation each adding exactly one card. Real touch devices were not tested.

**Verification correction for 7d3d35e:** that commit's message and the section above say `next build --webpack` passed, but the webpack build in that command failed on stale generated files (`.next/dev/types/routes.d 2.ts` and 37 other "… 2.*" copies, which look like iCloud Drive conflict copies of the Desktop-synced project; `node_modules/.bin` has similar copies) and the shell chain continued to the commit. After deleting the generated `.next` folder, `next build --webpack` passed on the same tree (compiled, routes generated). No tracked file in either repository is such a copy. Turbopack still hangs at "Creating an optimized production build" even with a clean `.next`, so that hang is a separate, undiagnosed issue. Recommendation: keep the project outside iCloud-synced folders (or exclude `node_modules`/`.next`) and verify the Turbopack build in CI.

## Kokoro-82M listening improvement — 2026-11-02

Implemented on `agents/frontend` in `frontend/`. The former browser device voice is replaced by the official Kokoro JS library and a lazy q8/WASM Web Worker. US/UK preferences select af_heart/am_michael or bf_emma/bm_george; normal/slow synthesis uses speed 1/0.75. Shared playback ownership, bounded WAV caching, input segmentation, cancellation on source/accent/unmount, object URL cleanup, visible loading, errors and retry are covered by tests. Model downloads begin with an explicit listen action. Existing recorded audio still plays.

Lesson explanations now provide listening for every example, reading paragraph, dialogue turn (alternating speakers), vocabulary word and vocabulary example. Hidden dialogue replies keep their transcript out of the listen button's accessible name. The first lesson exposes 23 listen buttons. Typed Turkish/Russian copy explains local synthetic speech and the initial model download. No new lesson answer keys, grading decisions, XP or content versions are sent/changed.

Verification on macOS/Chromium: 58/58 Vitest tests; TypeScript, ESLint, Prettier and diff whitespace checks passed. `scripts/check-kokoro.mjs` passed against a loopback fixture server with real model inference, all four voices, mono 24 kHz non-silent WAVs, no final-run uncaught browser errors and no mobile horizontal overflow. The same sentence measured 2.15 s normal and 2.925 s slow; UK primary was 2.375 s. US/UK secondary dialogue clips were 5.62/5.695 s. Mobile 390×844 and desktop 1280×900 screenshots were visually inspected. The smoke script saves ignored screenshots/WAVs under `frontend/test-results/kokoro-smoke/`; its fixture identity is not production authentication or persistent backend evidence. An earlier smoke run during live source edits hit a development hydration error; the stable final run passed the uncaught-error assertion.

Dependency handling: `kokoro-js` 1.2.1 and its transitive dependencies are locked. Override `sharp` to >=0.35.5; npm audit then reported zero high/critical vulnerabilities (18 moderate findings in the existing toolchain remain). Next dev created `frontend/AGENTS.md`; it is included because the framework recreates this guidance on startup.

Limitations: this changes teaching/practice playback, including the 179 dictation texts already eligible for daily listening practice. The 179 original scored lesson dictations remain media-dependent; reviewed recording mappings/publication are still outstanding. No R2 upload or deployment occurred. Real Safari/iOS, low-memory phones and human listening-quality review remain unverified. The first model download requires network access; cache availability depends on browser policy. See D-012 and `frontend/README.md` for the repeatable smoke command and provider download origins.

Build verification: final `npm run build -- --webpack` passed (compiled, TypeScript completed, all routes generated). The default `npm run build` again remained at “Creating an optimized production build” without further output for approximately one minute and was stopped; this matches the pre-existing local Turbopack issue documented above. No default-build success is claimed.

The final production Webpack worker was also exercised directly in Chromium through the built app's same-origin static assets: British slow speech produced a non-silent 145,244-byte 24 kHz WAV. This validates production worker loading/inference, not an authenticated production lesson session.

## Turkish/Russian teaching equivalents — 2026-11-02 (contract 0.11.0)

Implemented the native teaching layer requested by the user, who confirmed personal/non-commercial use. Lesson and vocabulary-group screens now offer Turkish, Russian or both independently of interface language. Existing English controls keep Kokoro; native text uses the backend's pre-generated Piper normal/slow WAVs, sharing playback ownership and stopping on unmount/source changes. Turkish/Russian text is never sent to the English voice or silently replaced with another language. Missing translations/audio and unreviewed status are explicit. Optional fields preserve the original UI against older backends.

Lesson examples, vocabulary meanings/examples, reading passages, dialogue turns and native explanations use source-bound study items. `findStudyItem` matches English source labels, including only explicit authored aliases for three localized English annotations. Reordered localized arrays, stale sources and ambiguous matches cannot silently attach another item's meaning. Hidden dialogue replies keep their translations hidden. Native paragraphs and UI messages have correct language attributes, and existing shared Tailwind components/tokens are retained.

The paired backend commit `0dd8772` provides the 0.11.0 contract, 329-lesson teaching projection, a read-only bundled/current-database export, offline Piper builder, catalogue-only WAV serving and read-only Compose mount. The generated local pack has 4,467 language/text assets and 8,934 checksum/PCM-verified normal+slow clips. All 4,630 available native text occurrences across 329 live lesson responses were bound to clips. Source coverage per language: 701 examples, 1,302 word meanings, 291 existing explanations, 11 vocabulary examples, 9 dialogue turns and 1 reading. Remaining per language: 989 vocabulary examples, 796 dialogue turns, 128 readings. The two complete teaching samples are greeting lesson 83 and the new-neighbour lesson. This is infrastructure and verified source coverage, not a claim of complete trilingual reading/dialogue content or expert-reviewed audio.

Verification: 62/62 Vitest tests; TypeScript, ESLint, Prettier and production Webpack build passed. Added tests for native language/slow-file selection, shared stop behavior, explicit missing Russian without Turkish fallback, reordered English alignment and annotated aliases. `scripts/check-study-audio.mjs` passed through the real local Rust API with a synthetic disposable-account session: Turkish normal and Russian slow WAV responses at 22,050 Hz, both-language reading and vocabulary views, no uncaught browser errors or horizontal overflow. Mobile 390×844 and desktop 1280×900 screenshots were visually inspected. Artifacts are ignored under `frontend/test-results/study-audio/`. Earlier smoke attempts raced API startup or targeted the visually hidden radio input; the saved script polls readiness and clicks its visible label, and passed.

Backend verification: 68 Rust unit/manual-coverage tests, all four disposable PostgreSQL suites (including official test-key auth), 10 Python tests, strict Clippy/rustfmt, contract checks, 273 traced JSON responses, seven live response schemas and all generated WAV checks. No production account/data operation, R2 upload, push or deployment occurred.

Setup: point backend `STUDY_AUDIO_DIR` to a complete immutable pack. The frontend does not download extra Piper models. See `frontend/README.md`, the backend workstream's `docs/MULTILINGUAL_STUDY.md` and D-031. Native audio files/models are intentionally not committed. Human translation/listening review, the listed translation backlog, real Safari/iOS/low-memory-device verification and separate R2 publication/deployment remain pending. The existing local Turbopack issue is not claimed fixed; production compilation was verified with Webpack.

The searchable vocabulary list also carries the same bilingual fields and playback controls; language selectors are hidden when an older backend supplies none of the new optional fields. The generated frontend schema is pinned to `agents/backend@0dd8772`.
