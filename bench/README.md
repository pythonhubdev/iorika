# Benchmarks

Every architectural decision in Iorika is settled here, not by opinion.

## Scenarios

| # | Scenario | Measures |
|---|---|---|
| S1 | Plaintext "hello world" | Raw transport + boundary overhead |
| S2 | JSON hello | Response encoding |
| S3 | Path + query params + header check | Routing and extraction |
| S4 | POST 1 KB and 10 KB JSON with validation | Body decode, bytes across the boundary |
| S5 | Handler awaits 2 ms simulated I/O | Async handoff and concurrency (stands in for a database) |
| S6 | Small CPU task per request | Real parallelism across lanes (GIL, isolates) |
| S7 | gRPC/Connect unary over HTTP/2 | The canonical protocol path |

S5 is the most important: it predicts behaviour with native database drivers.

## Contestants

- **Ceiling:** `crates/iorika-ceiling` (pure Rust)
- **TS:** Node `http`, Fastify, Hono (Node), Bun.serve, Elysia, Encore.ts
- **Python:** uvicorn + Starlette, FastAPI, Granian, Robyn, django-bolt
- **Dart:** `dart:io` HttpServer, shelf, Dart Frog
- **Iorika:** Rust-core mode and adapter mode, per language

## Method

- Linux; load generator on a separate machine or pinned to separate cores.
- Tools: `oha` / `wrk2` (HTTP/1.1), `h2load` (HTTP/2), `ghz` (gRPC).
- Fixed core count per contestant; report per-core and whole-machine.
- Warm up, at least 5 runs, report the median and spread.
- Record: requests per second, p50/p99/p99.9 latency, CPU time per request, RSS, startup time.
- Lead with **throughput at a latency target** (e.g. p99 < 10 ms), not peak requests per second.

## Pass/fail threshold

A language keeps the Rust core only if it beats that language's best native
server by about **1.5× on S4 and S5 at equal p99**. Otherwise adapter mode
becomes the default for that language.

## Layout

- `scenarios/`: scenario definitions and payloads, shared by all contestants
- `contestants/<lang>/`: one app per contestant
- `runner/`: load-generator driver and result schema
- `results/`: curated, dated results with machine specs (`results/raw/` is git-ignored)
