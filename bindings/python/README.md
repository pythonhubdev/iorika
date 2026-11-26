# bindings/python

Python lane for Iorika. **Empty on purpose** until spike 2.

Planned: PyO3 + maturin (mixed layout: a native `iorika._native` module plus a
pure-Python API on top). Ship an abi3 wheel (CPython 3.12+) and a separate
free-threaded (3.14t) wheel.

Spike question: push (Rust calls the handler) vs pull (the asyncio loop awaits
the next request from Rust). Compare against Granian, uvicorn and django-bolt.
