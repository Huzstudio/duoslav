# Duoslav

Duoslav is an English-learning application for Turkish and Russian speakers. The web app provides lessons, vocabulary, practice, and progress tracking. The Rust API owns authentication, scoring, and persisted learning state.

**Live sites** · [duoslav.ru](https://duoslav.ru/) defaults to Russian · [duoslav.com](https://duoslav.com/) defaults to Turkish. A saved language preference takes priority.

| Path | Responsibility |
| --- | --- |
| [`frontend/`](./frontend) | Next.js web app and browser tests |
| [`backend/`](./backend) | Rust API, PostgreSQL migrations, and reviewed curriculum inputs |
| [`contracts/`](./contracts) | Shared OpenAPI contract consumed by the frontend |
| [`deploy/`](./deploy) | Compose overrides and operational templates |
| [`docs/`](./docs) | Architecture, release checks, and handoff notes |

## Local development

Use Node.js 24, npm, and Docker Compose. Run the stack with a local development password and an explicit project name.

```sh
cp .env.example .env
docker compose -p duoslav-local up -d --build db backend
```

```sh
cd frontend
npm ci
DUOSLAV_API_PROXY=http://localhost:8080 npm run dev
```

For interactive work without the backend, use `npm run dev:fixtures` in `frontend/`. Fixture mode is rejected by production builds. A new database needs a local curriculum import before it contains lessons.

## Verification

```sh
cargo test --locked --manifest-path backend/Cargo.toml --lib
cd frontend
npm run typecheck
npm run lint
npm test
npm run build -- --webpack
```

Run `npm run api:types` from `frontend/` after changing the shared API contract. See [testing](./docs/TESTING_AUTH.md) for the disposable database and official test-key flow.

## Source and deployment

This repository combines the frontend and backend from the original development branches. The [handoff](./docs/STATUS.md) records both source commits. Historical development branches and private legacy curriculum inputs remain in the original private workspace. See [content migration](./docs/CONTENT_MIGRATION.md) for source-dependent verification.

The live sites use their existing production deployment. See the [production checklist](./docs/PRODUCTION.md) before any source cutover. GitHub Actions verifies builds and tests without deploying to the live hosts.
