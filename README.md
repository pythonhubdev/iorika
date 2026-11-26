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

## Getting started

```bash
cargo check --workspace
```

## Roadmap (spikes)

1. `iorika-ceiling` + benchmark runner
2. Python lane: push vs pull handoff
3. Node lane (napi-rs) on Node and Bun
4. Bun FFI lane (experimental)
5. Dart lane: raw `dart:ffi` vs flutter_rust_bridge

Each spike ends with recorded benchmark numbers and a keep/drop decision.
