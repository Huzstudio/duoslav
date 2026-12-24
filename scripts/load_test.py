#!/usr/bin/env python3
"""Read-only loopback benchmark. No learner submissions or credentials are sent."""

import argparse, concurrent.futures, json, math, platform, time, urllib.request, urllib.parse, pathlib

ap = argparse.ArgumentParser()
ap.add_argument("--base-url", default="http://127.0.0.1:8080")
ap.add_argument("--concurrency", type=int, default=20)
ap.add_argument("--requests", type=int, default=1000)
ap.add_argument("--output", type=pathlib.Path)
args = ap.parse_args()
assert urllib.parse.urlparse(args.base_url).hostname in {
    "127.0.0.1",
    "localhost",
}, "Only authorized loopback benchmarks are supported"
assert 1 <= args.concurrency <= 100 and 1 <= args.requests <= 10000
paths = [
    "/api/v1/curriculum",
    "/api/v1/lessons/83",
    "/api/v1/lessons/94",
    "/api/v1/lessons/0",
]


def call(i):
    start = time.perf_counter()
    ok = False
    size = 0
    try:
        with urllib.request.urlopen(
            args.base_url + paths[i % len(paths)], timeout=30
        ) as r:
            data = r.read()
            size = len(data)
            body = json.loads(data)
            ok = r.status == 200 and (
                "levels" in body or body.get("id") in ["83", "94", "0"]
            )
    except Exception:
        pass
    return (time.perf_counter() - start) * 1000, ok, size


for i in range(20):
    assert call(i)[1], "Warmup failed"
started = time.perf_counter()
with concurrent.futures.ThreadPoolExecutor(max_workers=args.concurrency) as executor:
    results = list(executor.map(call, range(args.requests)))
elapsed = time.perf_counter() - started
latencies = sorted(r[0] for r in results)


def percentile(p):
    return round(latencies[max(0, math.ceil(len(latencies) * p) - 1)], 2)


result = {
    "environment": {
        "os": platform.system(),
        "architecture": platform.machine(),
        "logical_cpus": __import__("os").cpu_count(),
    },
    "scenario": "25% curriculum, 75% lesson public reads; new HTTP connections via Python urllib; no TLS or provider calls",
    "concurrency": args.concurrency,
    "requests": args.requests,
    "errors": sum(not r[1] for r in results),
    "elapsed_seconds": round(elapsed, 3),
    "requests_per_second": round(len(results) / elapsed, 2),
    "p50_ms": percentile(0.5),
    "p95_ms": percentile(0.95),
    "p99_ms": percentile(0.99),
    "bytes_received": sum(r[2] for r in results),
}
print(json.dumps(result, indent=2))
if args.output:
    args.output.write_text(json.dumps(result, indent=2) + "\n")
