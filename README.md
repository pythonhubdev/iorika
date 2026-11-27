<p align="center">
	<img src="assets/logo.webp" alt="Iorika — Build your own way." width="600">
</p>

An **experimental** polyglot backend framework: a Rust transport core with
idiomatic lanes for **TypeScript**, **Python** and **Dart**.

Current scope is the **HTTP layer only**. Databases are handled by each
language's native packages (Drizzle, SQLAlchemy, Dart ORMs). Every architectural
choice has to earn its place in the benchmarks first.

## Layout

| Path | Purpose |
|---|---|
| `crates/iorika-core` | Rust transport core: HTTP, routing, handoff to language lanes. No host-language code. |
| `crates/iorika-ceiling` | Pure-Rust hello server: the performance upper bound. |
| `bindings/python` | PyO3 + maturin lane *(empty, spike 2)* |
| `bindings/node` | napi-rs lane for Node and Bun *(empty, spike 3)* |
| `bindings/bun-ffi` | Experimental `bun:ffi` lane *(empty, spike 4)* |
| `bindings/dart` | `dart:ffi` lane over a C ABI *(empty, spike 5)* |
| `examples/hello` | The same hello app in each language |
| `bench/` | Scenarios, contestants, runner and committed results |
| `Taskfile.yaml` | Every build, lint, test and run command |

## Rust stack

| Concern | Crate | Notes |
|---|---|---|
| Async runtime | `tokio` | Shared by hyper, quinn and rustls. Lanes hand work across threads through Tokio channels and wakers. |
| HTTP/1.1 + HTTP/2 | `hyper` 1.x, `hyper-util` | hyper has its own HTTP/1 code and uses `h2` for HTTP/2. `hyper-util` serves both on one port. |
| HTTP/3 | `h3`, `h3-quinn`, `quinn` | Same `http` types as hyper. **Pre-1.0**, so it sits behind the `http3` feature. |
| TLS | `rustls` (aws-lc-rs), `tokio-rustls` | ALPN picks `h2` or `http/1.1`. QUIC reuses the same rustls config. |
| Shared types | `http`, `bytes`, `http-body-util` | `Bytes` keeps request and response bodies copy-free up to the language boundary. |
| Routing | `matchit` | Radix-tree router. Routes get a numeric ID at registration. |
| Sockets | `socket2` | `SO_REUSEPORT`, `TCP_NODELAY` and backlog, for thread-per-core. |
| Allocator | `mimalloc` (default), `tikv-jemallocator` | Only binaries pick an allocator; library crates never do. |

All versions live once in the root `Cargo.toml` under `[workspace.dependencies]`.

### `iorika-core` features

| Feature | Default | Enables |
|---|---|---|
| `http1` | yes | HTTP/1.1 |
| `http2` | yes | HTTP/2 (h2c, and over TLS via ALPN when `tls` is on) |
| `tls` | no | rustls TLS termination |
| `http3` | no | HTTP/3 over QUIC (experimental; implies `tls`) |

Whatever protocol a request arrives on, it reaches a lane as the same
protocol-neutral handoff: route ID, method, path, headers and body bytes.
Adding a protocol never changes a binding.

## Getting started

Commands run through [Task](https://taskfile.dev) (`brew install go-task`),
which will also drive the Python, Node, Bun and Dart lanes as they land.

```bash
task                  # list all tasks
task check            # type-check the workspace
task check:features   # every feature combination (TLS, HTTP/3, allocators)
task lint             # clippy, warnings as errors
task test             # tests with all features
task ci               # fmt:check + lint + check:features + test
task build:release    # optimised build for benchmarks
task ceiling -- --threads 4   # run the ceiling server (args after --)
```

## Roadmap (spikes)

1. `iorika-ceiling` + benchmark runner: hyper on Tokio's work-stealing runtime
   vs thread-per-core, compared with actix-web and may-minihttp on S1 and S5
2. Python lane: push vs pull handoff
3. Node lane (napi-rs) on Node and Bun
4. Bun FFI lane (experimental)
5. Dart lane: raw `dart:ffi` vs flutter_rust_bridge

Each spike ends with recorded benchmark numbers and a keep/drop decision.
