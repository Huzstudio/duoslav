# Local backend measurements

November 1, 2026, Europe/Istanbul. These are loopback read benchmarks, not production capacity verification.

Environment: Apple Mac17,3, arm64, 10 logical CPUs, 16 GiB RAM; macOS; native PostgreSQL 17.11 on the same host; optimized Rust release build, SQLx pool maximum 10. Dataset: 254 lessons, 3,985 questions, no real users or progress. The load generator uses Python threads and new HTTP connections, without TLS, Caddy, Next.js or external providers.

Scenario: 25% `/curriculum` and 75% `/lessons/83`, `/lessons/94`, `/lessons/0`, after 20 warmup requests, at 20 concurrent clients. Every response was read and parsed; success required expected response identifiers. Raw JSON results are in `docs/measurements/`.

| Run | Requests | Errors | p50 ms | p95 ms | p99 ms | Requests/sec |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Full-payload curriculum baseline | 1,000 | 0 | 21.77 | 92.60 | 110.72 | 567.49 |
| SQL summary projection and cached levels | 1,000 | 0 | 10.18 | 40.35 | 55.65 | 1,235.45 |
| Same projection, larger sample | 10,000 | 0 | 9.49 | 37.65 | 46.86 | 1,339.46 |
| Final localized payloads with teaching/modules | 10,000 | 0 | 10.25 | 40.29 | 49.27 | 1,255.53 |

The final run includes the expanded teaching material and localized module payloads; earlier runs measured the smaller initial response. Current lesson counts remain 254 / 3,985; immutable older source versions are retained after reimports.

The change avoids transferring and deserializing complete curriculum answer payloads when serving summaries. It also restores source curriculum order (Pre-A1 lesson 83 first) rather than numeric lesson order (B1 lesson 0 first). Raw lesson payloads stay server-side.

```sh
cargo build --locked --release --manifest-path backend/Cargo.toml
DATABASE_URL=postgres://localhost/lingo_perf_test backend/target/release/lingo-api import-content
DATABASE_URL=postgres://localhost/lingo_perf_test BIND_ADDR=127.0.0.1:18080 backend/target/release/lingo-api
# In another shell:
python3 scripts/load_test.py --base-url http://127.0.0.1:18080 --concurrency 20 --requests 10000
```

The proposed ordinary-read target (<300 ms p95, <1% errors at 20 concurrent clients) passed this local scenario. Authentication hashing, authenticated writes, long-running reviews, provider calls, cold-start behavior, sustained load, resource-constrained containers and actual server performance still require separate measurements. The short runs do not establish sustainable throughput. A one-connection database regression test separately checks session creation/progress to prevent nested connection acquisition while a transaction holds the pool.

# Native backup/restore drill

A custom-format dump of the dedicated `lingo_perf_test` database was restored into a new `lingo_restorecheck_test` database using PostgreSQL 17 `pg_dump`/`pg_restore --exit-on-error --no-owner --no-acl`. No existing data was overwritten. Restored query result: **254 current lessons and 3,985 questions**. Dumps remain local under `/tmp` and are not committed.

Actual executed command pattern (local test role/port only):

```sh
pg_dump -h 127.0.0.1 -p 55432 -U macbook -d lingo_perf_test -Fc --no-owner --no-acl -f /tmp/lingo-native-restore.dump
createdb -h 127.0.0.1 -p 55432 lingo_restorecheck_test
pg_restore -h 127.0.0.1 -p 55432 -U macbook -d lingo_restorecheck_test --exit-on-error --no-owner --no-acl /tmp/lingo-native-restore.dump
psql -h 127.0.0.1 -p 55432 -d lingo_restorecheck_test -c "SELECT count(*),sum(jsonb_array_length(payload->'questions')) FROM current_lessons JOIN lesson_versions USING(lesson_id,content_version);"
```

This verifies native schema/content restore only. Backend Compose backup/isolated restore scripts and PostgreSQL/backend restart persistence subsequently passed in Linux CI at `4fe086b`, run https://github.com/berkayhuz/lingo/actions/runs/41304675347. Off-server backup scheduling, encrypted retention, full website deployment and rollback compatibility on an actual server remain pending. The first GitHub CI build succeeded, including a Linux Docker image build; local Docker daemon remains unavailable.

A second native restore drill copied the latest isolated integration-test schema to a fresh `lingo_restore_flow_test` database. Source and restored snapshots matched exactly: **2 synthetic users, 17 answers, 154 XP, 1 completion and 4 sessions**. No personal legacy data was used. This adds learner-state evidence to the content-only drill; neither drill proves off-server retention or production recovery time.

## Original-course Docker measurements and recovery — November 1 continuation

Dataset: **329 lessons / 4,810 activities**, no learner records, PostgreSQL 17 arm64 and release Rust arm64 containers in the unique `lingo-expansion-perf` project. Backend is capped at one CPU/512 MiB and database at one CPU/768 MiB. Host remains the same 10-logical-CPU Apple machine. Loopback HTTP at 127.0.0.1:18081 goes directly to the backend; no TLS, Caddy, Next.js or provider requests. Twenty warmup requests precede the same 25% curriculum / 75% legacy-lesson read mix. Every response is parsed and checked. The frontend browser suite ran separately on its own database; this is not an otherwise idle production capacity test.

| Runtime | Concurrent clients | Requests | Errors | p50 ms | p95 ms | p99 ms | Requests/sec |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| Projection-only module query, 0b452d4 | 20 | 3,000 | 0 | 202.29 | 1003.63 | 1118.34 | 54.37 |
| Version-revalidated public cache, a8986ea | 20 | 3,000 | 0 | 14.46 | 41.96 | 61.98 | 1123.78 |

The final read scenario meets the documented local <300 ms p95 / <1% error target. It does **not** establish sustainable throughput, cold-cache latency, authenticated write performance, vocabulary/placement performance, provider latency or production-server capacity. Cache entries are public and locale-specific; every request still checks actual current content IDs/hashes/positions in PostgreSQL. An integration regression verifies immediate visibility after independent publication and separate TR/RU responses.

Earlier 10-client discovery runs occurred alongside Docker compilation and showed p95 1716.88 ms before module projection, 1713.73 ms with projection and 121.00 ms with the cache. These are retained as contended observations, not a controlled speedup claim. A further 20-client cached run gave 36.20 ms p95; the table uses the final exact runtime image. All raw measurements are committed under `docs/measurements/expansion-docker-*.json`.

Executed command pattern:

```sh
python3 scripts/load_test.py --base-url http://127.0.0.1:18081 --concurrency 20 --requests 3000 --output /tmp/lingo-expansion-final-20.json
```

The final a8986ea container/database were restarted and all seven live schema probes passed. Its custom-format dump restored into a fresh **unexposed tmpfs restore-db** with **329 lessons, 4,810 activities and 12 migrations**; this benchmark dataset intentionally had zero users. A separate paired browser/recovery run at 0b452d4 restored 329 lessons, two actual browser/API-registered users and all 12 migrations. Full a8986ea browser tests and PostgreSQL persistence/isolation/idempotency tests passed separately. Only owned local test services were stopped, volumes retained, and the unrelated local application was preserved. No production data was restored or modified.
