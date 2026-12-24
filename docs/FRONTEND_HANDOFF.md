## 2026-11-03 — complete multilingual study candidate

Implemented a direct mobile/desktop listening entry, filters and persisted focused sessions; ready English MP3 playback without browser model downloads; local speech recording/transcription and automatic writing feedback; dialogue and irregular-verb pages; C2 lesson presentation; explicit offline packages with owner-checked/idempotent synchronization; publication without an independent-human gate; and current reminder/source notices. Google/Apple OAuth stays hidden as explicitly excluded.

Verified 60 frontend tests, TypeScript, ESLint and a Webpack production build. Real disposable-API browser checks passed native TR/RU MP3 playback, reading/vocabulary alignment, ready English and pitch-preserving slow playback, dialogue grading with bilingual feedback, irregular verbs, actual microphone capture through the local Whisper worker, offline reload, pending-answer preservation across session expiry, authenticated replay without duplicate XP, and mobile/desktop C2 layouts. No speech-model download occurred. A fast manual playback cancels the pending autoplay timer, covered by a regression test.

Schema is pinned to backend contract 5cc84dc (0.12.0); later backend edf3113 changes only bulk publisher concurrency. Generated local reports are ignored. Production image publication/activation and final smoke remain pending; this candidate is not yet claimed live.

# Status and Handoff

Last updated: November 1, 2026, Europe/Istanbul.

## Completed work

- Inspected the project root and previous README.
- Initially preserved the previous README unchanged in docs/REQUIREMENTS.md.
- Read the legacy AGENTS.md, README.md, and content format documentation.
- Listed top-level `.assets` sources and vocabulary audio filenames.
- Created product, architecture, migration, development plan, acceptance, and agent documents for the new application.
- Translated all 10 newly prepared project documents into English at the user's request, including the detailed requirements. Source filenames and application language requirements remain unchanged.

- Added Cloudflare Turnstile and Resend requirements across agent instructions, README, product, architecture, requirements, plan, acceptance criteria, and decisions. No provider integration or configuration was performed.

- Added `.github/CODEOWNERS` with `@berkayhuz` as the default owner for all repository files. This does not configure branch protection or mandatory approvals.

- Added a mandatory commit policy to AGENTS.md: each completed logical change requires a descriptive English Conventional Commit subject and a body explaining the change, rationale, and verification. Reviewed the staged documentation diff and ran `git diff --cached --check`; no application tests were needed for this documentation-only change.

- Clarified omitted-apostrophe acceptance in requirements, migration regression cases, and acceptance criteria: ordinary answers such as `its` for `It's` count as correct without penalty; targeted grammar distinctions remain protected. Documentation diff checks passed; assessment code and regression tests remain unimplemented.

## Not yet implemented

New application code, dependency installation, database setup, Docker Compose setup, full source inventory, content conversion, R2 uploads, and application tests have not been completed. Test and capacity claims in legacy documentation were not revalidated during this work. DOCX and MP3 contents have not been reviewed in detail.

## Verification

This delivery contains documentation only. Before translation, 10 documents, 9 local Markdown links, and byte-for-byte preservation of the original requirements were verified. The original README SHA-256 was `984ef975f6f3a89e736d32ec9a016fc02c68e1aba528538ccbfde4583d8ba04e`.

The English requirements are a translation, so they no longer have the original file's byte content or checksum. After translation, Python checks verified all 10 documents were nonempty, all 9 local Markdown links resolved, no Turkish-specific characters remained, and the four detailed requirement sections retained their original item counts (23 technical, 42 content and learning, 39 frontend, and 38 backend). Source filenames containing non-English characters were intentionally preserved. Application tests have not been run.

The Turnstile/Resend documentation update adds two technical, one frontend, and two backend requirements (current totals: 25 technical, 42 content and learning, 40 frontend, 40 backend). Local document links and sequential requirement numbering were rechecked after the update. Official Cloudflare and Resend references were consulted; integrations remain unimplemented.

## Dependencies and open questions

- Actual server CPU/RAM/disk specifications and expected concurrent usage are unknown.
- R2 bucket, domain, and access configuration have not been verified; do not write secret keys into documentation.
- Turnstile site/secret keys and allowed hostnames have not been configured or verified.
- Resend API/webhook keys, sender domain/DNS, and actual email delivery have not been configured or verified. The email provider is Resend, not an open selection.
- Google/Apple and speaking/pronunciation provider access has not been verified.
- Full source content and translation coverage, the C2 content gap, and editorial review status require investigation.
- These dependencies do not block local development or source inventory.

## Next concrete task

PLAN.md phase 1: produce a machine-readable source inventory and evidence-based coverage report without modifying source materials; verify legacy identifiers, assessment rules, and migration sources. Then proceed to the technical foundation in phase 2.

## Update template

At each meaningful handoff, record the date, completed work, changed files, executed checks and results, open issues, external dependencies, and next concrete step. Do not include lengthy command output or secrets.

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

## Complete native teaching coverage and release preparation — 2026-11-02

Paired backend `9a1f135` (contract 0.11.1) completes all existing meaningful TR/RU teaching text across 329 lessons: per language 701 examples, 1,302 meanings, 1,000 vocabulary examples, 805 dialogue turns, 128 reading paragraphs/headings and 291 native explanations. All remain unreviewed, with explicit authored/machine provenance. It adds 1,912 source-bound pairs, pinned local translation drafting and corrections including all fifteen original C1 readings. This closes presence gaps in existing sections; it does not create absent lesson sections or claim human language/listening approval. The 179 original scored dictations remain separately unverified.

Regenerated schema from that immutable backend commit. The reading UI preserves the sole decorative email separator (`179:reading:7`, em-dash) while suppressing its English/native speech and missing-translation controls. Docker production builds explicitly use the verified Webpack pipeline because local default Turbopack repeatedly stalled. Extended the real-API smoke to the newly translated C1 collocation reading in both languages/mobile and the formatting separator.

Verification: 62 tests, TypeScript, ESLint and production Webpack build passed. The expanded browser smoke is pending the final immutable audio pack. Backend code checks passed: 71 unit/manual-coverage tests, four disposable PostgreSQL suites, 14 Python tests, strict Clippy/rustfmt and full OpenAPI validation. Native audio generation is ongoing in a separate versioned pack, preserving the previous pack.

The user explicitly requested live deployment and commit/push when finished. Production backup restored in isolation; fourteen-migration rehearsal and topic replay preserved every aggregate fingerprint of existing users/progress/legacy content. A compatible backend rollback image is installed; production has not yet switched at this checkpoint. Next: complete audio/integrity/live-API/browser checks, build immutable amd64 frontend image, push branches, deploy with compatible rollback and record public verification. Keep shared production credentials and other host applications unchanged. Human review, real Safari/iOS and separate R2 publication remain limitations.

## Production hydration correction found during final audio verification — 2026-11-02

The Linux production bundle generated a valid 24 kHz English Kokoro WAV through the real authenticated local lesson, but repeated fresh documents exposed intermittent React 418 recovery. A Chrome DevTools breakpoint at the mismatch captured the expected ApiProvider loading div and an unexpected charset meta element from the head. Thirty development navigations did not reproduce it, so a single passing smoke was insufficient.

Moved the synchronous theme boot script from a manually supplied head to the start of body, before Providers, leaving metadata/head ownership to Next.js and retaining pre-paint theme setup. No hydration error is suppressed or filtered. The rebuilt production app passed forty fresh document loads. Added scripts/check-hydration.mjs for forty isolated authenticated lesson documents across mobile/desktop and light/dark system preferences. The final Linux image run remains the deployment gate.

Verification: production Webpack build, 62 tests, TypeScript and ESLint passed after the correction. Complete local native pack has 8,259 exact current assets / 16,518 verified WAVs / 3,169,923,848 audio bytes; obsolete translation audio was removed. Real API audit passed all 658 localized lesson responses, visible English/alias alignment and 24 normal/slow samples. Expanded native browser smoke passed, with mobile C1 and desktop screenshots inspected. The complete pack is installed on the server and every transferred checksum passed; production has not switched yet.

## Live multilingual release verified — 2026-11-02

Production is now https://lingo.huzstudio.com with runtime backend 9a1f135 and frontend 127db8f, release `/opt/lingo-platform/releases/9a1f135-127db8f`. The final native pack is `shared/study-audio/9a1f135-20261102-v2`: 8,259 current assets, 16,518 normal/slow WAVs and 3,169,807,112 bytes. All 4,227 meaningful teaching items per language have text/audio, covering existing examples, words, vocabulary examples, dialogue turns, reading paragraphs/headings and native explanations. No absent sections or expert approval are invented. Sixteen short Piper pairs were regenerated after an all-pair duration audit; every slow clip is now longer than normal. The prior server pack remains checksum-intact.

The exact Linux image passed forty fresh mobile/desktop light/dark-system lesson documents without React 418/runtime errors after the theme bootstrap correction. English Kokoro played a non-silent 103,244-byte 24 kHz WAV through the real local lesson UI; native normal/slow, both-language reading/vocabulary and separator controls passed. Mobile C1 and desktop screenshots were inspected. From the actual HTTPS production origin, a British slow Kokoro worker also generated a non-silent 145,244-byte 24 kHz WAV. No production authentication bypass/account/session was created.

Public checks passed: verified TLS, frontend/API readiness, both locale schemas, 329 lessons / 75 originals, no exposed answer keys/test fixtures, protected-route denial and production dummy-token rejection. All 658 localized lesson responses matched native text/source/audio identity and visible English/alias alignment; 24 normal/slow WAV samples passed. A current-database read-only teaching export exactly matched verified source items. All transferred media checksums passed. Backend has 71 passing unit/manual-coverage tests, all four disposable PostgreSQL suites, 15 Python tests and strict Clippy/format/contract validation; frontend has 62 passing tests, typecheck, ESLint and production Webpack builds.

Fresh final backup `/opt/lingo-platform/backups/lingo-20261102T160718Z.dump` was restored in isolated tmpfs and compared before publication. Migration rehearsal and actual activation preserved every aggregate fingerprint of three users, 20 sessions, 235 answers/XP rows, 15 completions, 219 reviews and 254 legacy lesson versions. Fourteen migrations are active, 75 originals imported idempotently with no protected editorial updates, and 19 topic states rebuilt. Shared credentials stay private/mode 0600; host TLS and unrelated applications remain unchanged/healthy. Rollback uses the prepared fourteen-migration-compatible 0dd8772 backend with the previous 20fda4c frontend, never the old ten-migration backend or a destructive database restore.

Remaining: human language/listening review, real Safari/iOS/low-memory-device verification and separate R2 publication. All translations/audio remain unreviewed. The 179 original scored media-dependent dictations are still separately unverified; C2 is not claimed. This release closes the requested existing TR/RU reading/dialogue/example presence gaps. Immutable runtime revisions remain separate from subsequent documentation/audit commits; main is not merged.


## Ready media and complete practice live — 2026-11-03

Production at https://lingo.huzstudio.com now runs frontend `b34fc47-amd64` and backend `edf3113-amd64`, release configuration `/opt/lingo-platform/releases/611e557-b34fc47`. `/listening`, `/dialogues`, `/verbs` and `/offline` return 200. The user excludes Google/Apple login and paid external AI, and explicitly waived mandatory human review.

Ready Kokoro English US/UK and Piper Turkish/Russian MP3s replace learning-path browser synthesis/model downloads; 28,120 files are verified in R2 and the versioned server mirror. Playback uses immutable caching, English pitch-preserving slow mode and native normal/slow files. There are 335 lessons, 50 modules, 1,326 vocabulary cards with complete examples, 179 ready original dictations, six initial C2 units, 14 supplemental dialogue missions and 69 irregular verbs. New local Harper writing feedback and private queued Whisper transcription expose bounded automatic assistance without invented semantic certification, pronunciation scores or human approval. Opt-in reminders and five-lesson offline downloads are enabled; pending offline answers survive session expiry and replay safely after authentication.

Verification: 60 frontend tests, TypeScript, ESLint, production Webpack/Linux image builds, real-API browser playback/assessment/microphone/offline/expiry/replay/C2/mobile/desktop flows and forty hydration documents passed. The exact Linux frontend image was tested against the real Rust API and CPU speech worker. Production verified HTTPS and auth boundaries, all 670 TR/RU lesson responses plus 24 downloaded native MP3 samples, ranges/ETag/immutable media responses and isolated production-host ASR. All 881 pre-switch source/progress fingerprints and the shared provider configuration checksum were preserved; the initial backup separately restored in isolation retained all 855 original fingerprints. No production synthetic learner was created. Services are healthy without restarts/OOMs at verification.

The first activation was automatically rolled back after a Compose tmpfs parse error; the corrected mount is live. Backup and schema-17-compatible rollback are documented in the backend STATUS. Later source/build/docs commits are distinct from the immutable runtime image revisions. Both agent branches are committed and pushed without merging main. Human editorial approval and real Safari/iOS/low-memory-device checks are not claimed. C2 contains six initial units and writing/speech feedback retains the documented limits.
