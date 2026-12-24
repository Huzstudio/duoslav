# Development Plan

This plan preserves the full required scope. STATUS.md is the current source of truth for implemented backend subsets, remaining phases and verification evidence. Delivering the first working slice does not mean the full product scope is complete.

## 1. Source and project review

- Inspect legacy data formats, identifiers, assessment logic, and progress behavior.
- Produce an educational-material inventory and an evidence-based coverage report.
- List translation gaps, the C2 gap, and external service dependencies.
- Output: source report, migration mapping design, and updated decisions.

## 2. Technical foundation

- Set up Next.js/TypeScript/Tailwind design system, Rust/Axum/SQLx, and PostgreSQL.
- Prepare Compose, Caddy, migrations, configuration examples, and basic CI checks.
- Establish authentication, authorization, and the OpenAPI contract.
- Add Turnstile to protected forms and backend validation; prepare Resend email jobs, templates, and secret-free configuration examples.
- Output: a locally running, reproducible system with documented commands.

## 3. First end-to-end flow with real content

- Import one real group of lessons into the new schema.
- Build learning path → explanation → questions → backend assessment → results.
- Verify persistent progress, reopening a lesson, and safe request retries.
- Output: a working learning slice with real content and persistent data.

## 4. Full content migration

- Migrate all legacy lessons and question types.
- Map vocabulary audio and the grammar document into the learning experience.
- Check Turkish/Russian content; prepare R2 migration and media manifests.
- Output: complete source migration supported by a comparison report; list outstanding editorial work separately.

## 5. Learning and personalization

- Onboarding preferences, placement, spaced repetition, mistake review, and vocabulary practice.
- Checkpoints, tests, daily goals, XP, streaks, badges, and progress views.
- Cross-device synchronization, pending operations, and offline lesson packages.
- Output: verified learning and synchronization acceptance scenarios.

## 6. Remaining product capabilities

- Google/Apple login, Resend-backed email verification/password reset, profile, and user data management.
- Verify Turnstile failure/retry handling, Resend delivery/webhook processing, and duplicate-send protection with actual configured providers.
- Audio controls, microphone flows, real speaking/pronunciation services, and alternative activities.
- Administration, content versioning, issue reports, and editorial review.
- Dark theme, accessibility, and missing translations.
- C2 content planning and editorial review; never mark missing content complete.
- Output: externally verified integrations and an explicit dependency list.

## 7. Release preparation

- Critical security checks, realistic load tests, and mobile/desktop visual inspection.
- Backup, isolated restore, monitoring, and rollback rehearsal.
- Setup and operations instructions; verified acceptance report.
- Output: a reproducible release package; deployment to a real server separately requires access and authorization.
