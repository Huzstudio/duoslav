# Acceptance Criteria

For every item, record status, verification commands or steps, date, and relevant output in the delivery report. This checklist has not passed as a whole. Checked items below are backend-only evidence from November 1, 2026; frontend integration and production release remain unverified. Mark missing external access as blocked.

## Content

- [ ] All sources are classified; lessons and materials are traceable to target records.
- [ ] Source/target counts are compared and every difference is explained.
- [x] Repeated import does not duplicate lessons or questions; identifiers remain stable.
- [ ] All legacy question types, explanations, and answer alternatives are usable.
- [ ] Audio and grammar materials are mapped using verified contents.
- [ ] Turkish/Russian translation gaps are reported; published content has no missing explanations.
- [ ] Existing Pre-A1–C1 coverage and the C2 target are reported separately.

## Learning and interface

- [ ] A new learner can proceed from onboarding to a lesson, its results, and the next lesson.
- [ ] Placement, checkpoints, and level tests follow documented rules.
- [ ] Mistakes are explained; typo tolerance does not accept changed negation or meaning.
- [x] Ordinary typed answers accept omitted apostrophes (`its cold` for `It's cold.`, `i dont know` for `I don't know.`, `im ready` for `I'm ready.`) without losing points; display standard spelling as guidance.
- [x] Apostrophe tolerance preserves possession/contraction distinctions in explicitly targeted questions and does not accept changed negation or meaning.
- [ ] American/British variants are assessed according to question purpose.
- [ ] Vocabulary review, personalization, and progress operate on real records.
- [ ] Mobile keyboard behavior, keyboard navigation, screen reader labels, and reduced motion are checked.
- [ ] Loading, error, empty, and disconnected states behave clearly.
- [ ] Audio/microphone states and accessible alternatives work; no fabricated pronunciation scores.

## Backend and data

- [x] Users cannot read or modify another account's progress or private media.
- [x] Unauthorized users cannot publish content or perform administrative actions.
- [x] Assessment and rewards are server-side; initial payloads do not expose answer keys.
- [x] Retrying the same operation applies progress and rewards once.
- [ ] Interrupted lessons, device changes, and reconnection do not lose data.
- [ ] Downloaded offline packages support lesson completion and reliable synchronization.
- [ ] Daily goals and streaks remain consistent across time zone and day-boundary cases.
- [ ] Password reset, external login providers, session revocation, and data deletion are verified.

- [ ] Protected forms require successful backend Turnstile validation; missing, invalid, expired, reused, wrong-hostname, and wrong-action tokens are rejected.
- [ ] Turnstile expiration/provider errors preserve input and offer retry; production has no test-key bypass.
- [ ] Resend sends localized verification/reset emails; links expire and are single-use, and retries do not create duplicate messages.
- [ ] Email delivery state distinguishes API acceptance from delivery; webhook signatures and duplicate events are handled correctly.
- [ ] Turnstile/Resend secrets stay server-side, and actual sender-domain/hostname configuration is verified before release.

## Operations and delivery

- [ ] Documented Compose commands work in a clean environment.
- [x] Data survives service restarts; PostgreSQL is not exposed publicly.
- [ ] R2 access, upload limits, and private recording protection are checked.
- [ ] Client bundles, source control, and logs contain no secrets.
- [x] Backup restoration is tested in isolation and rollback procedures are documented.
- [x] Performance targets, test environment, and measured results are recorded.
- [x] Executed checks and remaining blockers are accurately recorded in STATUS.md.

## Backend verification evidence — November 1, 2026

Checked learning/assessment criteria are covered by `cargo test --manifest-path backend/Cargo.toml` (17 unit tests, including canonical Turkish/Russian sweeps and 56 legacy fixtures). Checked persistence, ownership, roles, operation retries and import criteria are covered by the disposable PostgreSQL [integration suite](../backend/tests/learning_flow.rs), run with `TEST_DATABASE_URL=.../lingo_backend_test cargo test --manifest-path backend/Cargo.toml -- --include-ignored`.

Backend Compose restart persistence and the actual backup/isolated restore scripts passed in [Linux CI at 4fe086b](https://github.com/berkayhuz/lingo/actions/runs/41304675347). The web profile, Caddy HTTPS and production environment have not been exercised. Native learner-state restore, read benchmark targets/results and the proposed load budget are recorded in [PERFORMANCE.md](PERFORMANCE.md); rollback procedures and pending production rehearsals are in [OPERATIONS.md](OPERATIONS.md). [STATUS.md](STATUS.md) records the precise current scope and newer focused checks.

All other criteria remain unchecked deliberately. An imported record, configured adapter, passing normalization test or successful backend container check does not establish editorial approval, real provider success, complete frontend integration or release readiness.
