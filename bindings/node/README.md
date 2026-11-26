# bindings/node

TypeScript lane for Node.js **and** Bun via Node-API. **Empty on purpose** until spike 3.

Planned: napi-rs, a single prebuilt binary that both runtimes load.

Spike question: does the same binary perform on both Node and Bun (Bun's worker
lifecycle differs from Node's), and is push or pull the better handoff?
Compare against Fastify, Hono and Bun.serve.
