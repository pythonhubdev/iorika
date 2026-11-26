# bindings/bun-ffi

**Experimental** Bun-only lane using `bun:ffi` over a C ABI. **Empty on purpose** until spike 4.

Bun's docs mark `bun:ffi` as experimental and not for production, and
threadsafe `JSCallback` is itself experimental. This exists only to measure
whether it beats napi-rs on Bun by enough to justify that risk.
See https://bun.com/docs/runtime/ffi
