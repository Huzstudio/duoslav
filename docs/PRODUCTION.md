# Duoslav production checklist

The repository consolidation is a source move. The existing deployment for `duoslav.ru` and `duoslav.com` continues to serve the currently installed images and configuration. This repository has no production deployment workflow.

Before a separately approved cutover:

1. Identify the actual active frontend and API image digests, release paths, Compose project, database volume, proxy hostnames, TLS configuration, media mounts and rollback target from the server. The [previous deployment record](./PREVIOUS_DEPLOYMENT.md) is context for the earlier infrastructure, not evidence for the current hostnames.
2. Back up the live database and rehearse restore and additive migrations on an isolated instance. Keep the existing database, users, sessions, lesson versions and media identifiers.
3. Build both images from the same reviewed Duoslav commit and verify them with a disposable database and the same-origin API proxy. Validate domain-specific authentication, email origins, provider hostnames, locale defaults and media access for both domains.
4. Prepare rollback to the verified compatible images and existing configuration before attaching the new source to any production automation.

The Compose files use Duoslav defaults for new local stacks. The installed-release helper requires explicit `DUOSLAV_SERVER_ROOT` and `DUOSLAV_COMPOSE_PROJECT` values so it can target a verified installation. Preserve existing provider credentials and database settings on the server. Keep the old reverse proxy history as reference until the actual production configuration is audited.

Compatibility identifiers keep their existing values, including the session and preference cookies, offline cache/storage keys, request-idempotency keys and existing curriculum provenance. These strings bind persisted state and are separate from the displayed product name.
