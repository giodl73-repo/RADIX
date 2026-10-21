# Cold resident repository design question after EXP023

Measured: inactive normalized repositories own59.22%/58.94% of sparse native engine
requested retention (first8/final8 after75),68.49%/68.97% default. Reversed release
orders and3 fresh repetitions/backends conserve exact bytes, without new allocation
or residual after drop. Full resident semantics agree before destruction. This
passes the20% lead; confidence high in this corpus-specific ownership split.

Proposed prototype, not implemented: keep each inactive SeasonPackage/revision/
input-byte count, discard its derived repository, reconstruct before selection
commits. Keep active repository ready for borrowed query APIs. One viable design
has a separate inactive struct without repository; merely setting data empty while
leaving invalid active state is not acceptable. Preserve source packages rather than
changing raw details or export fields to save bytes.

Build/validate candidate repository while the old active and LRU remain untouched.
Only commit removal/promotion after success; failed selection must leave everything
unchanged. Stage new loads before eviction as today. Preserve8 identities and64MiB
input accounting, including oversized-active-alone behavior; keep exact original
revision hashes despite any normalization/export representation. Selection must not
refetch bytes or initialize a different backend. Default/sparse are both measured
leads; keep default behavior unchanged until actual adoption is separately justified.

Acceptance: independently compare complete query/detail/export/metadata and resident
order over load, refresh, invalid inputs, reselect, eviction and unload. Measure
requested retention/load peak and native/WASM reselect latency; include synthetic
failure injection for rollback and large/input-budget edge cases. Original browser
launch/75/eight/import/query/restart and250MiB remain mandatory. Cold rebuilding
trades CPU/allocation for retained space; native freed components are not a promise
of equally large wasm32/private-browser reductions. Physical Android remains separate.

Adopt now: measurement result and prototype task only. Prototype next: inactive
normalized repository removal/rebuild under reversible opt-in. Reject: claiming59%
realized saving, discarding source data/resident windows, mutating active before a
successful rebuild, or waiving the original250MiB gate.
