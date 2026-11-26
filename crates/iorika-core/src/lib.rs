//! Iorika core.
//!
//! Owns the transport (sockets, HTTP/1.1, HTTP/2), routing and the
//! request/response handoff to language lanes. It must stay free of any
//! host-language specifics: bindings in `bindings/` depend on this crate,
//! never the other way around.
//!
//! Intentionally empty until the first spike (see `bench/README.md`).
