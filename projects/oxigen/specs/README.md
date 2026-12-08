# Specification Ownership

No OXIGEN source grammar, public API, wire format, or package layout is frozen.
[The baseline](../docs/vtrace/SPECIFICATION_BASELINE.md) owns current and target
behavior. Add a derived specification here only when a work package needs it.

Keep Rust ownership/aliasing guarantees with rustc; keep wire identities with
their owner; distinguish runtime validation, compile-time rejection, and evidence.
