# Duoslav — Development Agent Instructions

## Getting started

This file applies to the new application under `duoslav/`. First read `README.md`, `docs/PRODUCT.md`, `docs/REQUIREMENTS.md`, `docs/ARCHITECTURE.md`, `docs/CONTENT_MIGRATION.md`, `docs/PLAN.md`, and `docs/STATUS.md`. Inspect existing code and any more specific AGENTS.md instructions.

The user's latest explicit instructions take precedence. Resolve ambiguity using existing project evidence; record routine decisions and their rationale in `docs/DECISIONS.md`. Do not silently make substantial scope or architecture changes.

## Purpose and scope

Build a mobile-first English learning platform taking learners from beginner to advanced levels, with Turkish and Russian interfaces. Aim for Duolingo-level usability and polish while creating an original visual identity. Deliver real content, backend integration, persistent progress, and verified learning flows rather than stopping at screen mockups.

The documented existing curriculum covers Pre-A1 through C1. C2 is a target requirement; do not present it as available until source inventory and new content review are complete. Verify counts and coverage against actual source data.

## Protect source materials

- Do not modify, delete, or write build output into `.assets/`; build the new application in the project root.
- Do not present the legacy application as the new product. Inspect and migrate useful behavior and content into the target architecture.
- Inventory all lessons, questions, answer alternatives, explanations, dialogues, and vocabulary.
- Preserve legacy identifiers or create deterministic mappings. Do not import old progress into a new account or overwrite existing data without user authorization.
- Do not duplicate lessons by treating generated JSON and its source text as separate content. Build output, dependencies, and secret files are not learning materials.
- Do not log, publish, or bulk-upload source `.env` files, databases, backups, or personal files to R2.
- Preserve source licenses and third-party notices during migration.

## Technical rules

- Frontend: Next.js, TypeScript, and a Tailwind-based design system.
- Backend: Rust, Axum, Tokio, and SQLx; one backend organized into modules.
- Database: PostgreSQL. Legacy SQLite is an import source only.
- Deployment: Docker Compose on one server, HTTPS through Caddy, and media in Cloudflare R2.
- Bot protection: Cloudflare Turnstile for registration, password login, password-reset requests, and verification-email resend requests. Validate tokens in the Rust backend using Siteverify before protected actions; never trust widget completion alone or silently bypass validation. Keep rate limits and CSRF protection.
- Transactional email: Resend for email verification, password resets, and required account/security messages. Send through backend background jobs with duplicate-send protection; keep API keys server-side. Localize templates in Turkish and Russian. Provider selection is settled; credentials and sender-domain setup may still be pending.
- Use shared Button, Input, Card, Dialog, and feedback components. Avoid repeating the same behavior across screens.
- Centralize design tokens. Apart from the base stylesheet needed for Tailwind setup and theme tokens, do not introduce page-specific CSS or CSS modules.
- Serve the API under `/api/v1`; keep the OpenAPI contract and frontend types consistent.
- Make correctness, XP, streak, authorization, and lesson completion decisions on the backend.
- Use transactions and idempotency for lesson and reward operations. Enforce user data isolation on every access.
- Do not send complete answer keys with initial question payloads; return appropriate explanations after assessment.
- Store passwords using secure hashing. Use HttpOnly cookies, Secure cookies in production, and CSRF protection. Never include secret keys in client bundles.
- Do not add Redis, microservices, or a cluster orchestrator initially; document a demonstrated need before changing this decision.

## Execution and verification

Break the plan into actionable steps and complete the next ready task. Do not stop over routine decisions while the user is offline. If required information is missing, continue independent work and record the blocker. Never invent credentials, payments, or permission to publish to external systems.

Do not simulate a successful integration when a service is missing. Development mocks must be explicitly separated and excluded from production. Never label content as expert-approved without human expert review.

Run relevant checks at each stage and record results. Write meaningful tests for answer assessment, user isolation, idempotency, content parity, and data persistence. Visually inspect mobile and desktop interfaces. Never report unexecuted tests as passed.

At each meaningful handoff, update `docs/STATUS.md` with completed work, evidence, remaining tasks, blockers, and the next concrete step. This file is the handoff record for long-running work and continuation from another chat.

Do not delete Docker volumes, reset production data, bulk-modify source materials, or run irreversible migrations. Check data compatibility and rollback procedures before deployment.

## Mandatory commit policy

- Every completed logical change must be committed before handoff, including code, configuration, documentation, and changes to this file. Group related edits into coherent commits; use separate commits for unrelated changes.
- Every commit must have a descriptive English subject and a nonempty English body. Use `type(scope): summary` for the subject, with an appropriate type such as `feat`, `fix`, `refactor`, `docs`, `test`, `build`, `ci`, or `chore`. Avoid vague messages such as "update", "changes", or "fix stuff".
- The body must explain what changed, why it changed, and how it was verified. State explicitly when checks were not run and why; never claim unexecuted checks passed. Include material limitations or follow-up work when relevant.
- Review the staged diff and run appropriate checks before committing. Stage only files belonging to the current change; never include secrets, generated artifacts, or unrelated user edits.
- Update `docs/STATUS.md` when required and include that update in the same logical commit. Do not leave completed agent-owned work uncommitted unless the user explicitly requests it. If committing is blocked, report the reason and the exact remaining work.
- Do not amend, squash, rewrite history, or force-push without explicit authorization. Commit creation does not grant permission to deploy or publish elsewhere; push only when authorized by the user or the active task.
