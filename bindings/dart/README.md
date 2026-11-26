# bindings/dart

Dart lane. **Empty on purpose** until spike 5.

Planned: a C ABI (cdylib) over `iorika-core`, used from raw `dart:ffi` with
native ports for the request path. flutter_rust_bridge is evaluated in the same
spike as an alternative. Its pure-Dart (non-Flutter) packaging is not yet
documented, so it has to prove itself in the benchmark.
Compare against `dart:io` HttpServer, shelf and Dart Frog.
