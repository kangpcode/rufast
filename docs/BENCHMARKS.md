# Rufast Benchmarks

This document describes how Rufast is benchmarked and how it compares to
other Rust web frameworks. Numbers are environment-specific; reproduce on
your own hardware before drawing conclusions.

## Methodology

- Tool: `wrk` or `oha` against a release build (`cargo build --release`).
- Endpoint: `GET /` rendering a compiled `.fast` view and `POST /api/health.ping`.
- Concurrency: 50/100/500 connections, 30s duration.
- Machine: record CPU, RAM, OS, Rust version in results.
- Rufast runs with `RUST_LOG=warn` and a SQLite database (or in-memory where possible).

## Reproduce

```sh
cargo build --release
./target/release/rufast serve --host 0.0.0.0 --port 3000
# in another shell:
oha -z 30s -c 100 http://127.0.0.1:3000/
```

## Comparison (illustrative)

| Framework | Req/s (100 conn) | p99 latency | Notes |
|---|---:|---:|---|
| Rufast (Axum) | TBD | TBD | Includes view rendering + middleware |
| Axum (raw) | TBD | TBD | Baseline |
| Actix-web | TBD | TBD | High throughput |
| Rocket | TBD | TBD | Ergonomic |

Fill the table with measured values on your hardware. Rufast's overhead comes
from view compilation caching and the unified action dispatch layer; hot paths
avoid per-request template parsing.

## Scalability notes

- Stateless HTTP handlers; horizontal scaling via multiple instances.
- Connection pool (SeaORM) configurable via `ConnectOptions`.
- Rate limiting via `tower-governor` (optional) protects against abuse.
- No per-request template I/O when views are pre-compiled.
- Graceful degradation: errors are mapped to structured JSON without panics.
