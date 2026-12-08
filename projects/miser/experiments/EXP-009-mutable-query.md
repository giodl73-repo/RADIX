# EXP-009: actual mutable Constraint replay

Hypothesis: the existing mutable sparse RowRef supplies the actual PR112 query
evaluator with unchanged results through refresh, removal, eviction and restoration,
while borrowing coherent window-specific identities and optional contracts.

Falsification: any mismatch in complete ordered matching full-key lists, full row
JSON, owner/slot/index invariants, removed/evicted-key absence, historical identity
semantics, contract references or restoration digests rejects the binding.

Workload: pinned 75-package corpus and actual partial cached realtime/TOI inputs.
Six first-eight mutation states plus every base-package eight-window checkpoint.
Real inputs use empty per-game/career providers and absent contracts. Synthetic
unit cases explicitly exercise positive provider paths/contracts and same-ID
historical variants. Do not represent synthetic input as observed rich coverage.

Separate PR112 manifest/lock; historical original/core-read consumer pins retained.
Mutable storage and core trait implementation shared, no copied query formulas.
Source/revision, exact dependency/input hashes, Rust/platform/profile and all raw
checkpoint counts/digests retained from a clean producer. New outputs only.

Validation: root and all three adapter fmt/Clippy/tests; report consistency and
negative checks; six local review lenses. Keep MISER-010 in progress. This is native
semantic integration, not production repository migration or a resource benchmark.
