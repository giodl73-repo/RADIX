# Pulse 09: sparse refresh, removal and window eviction

Question: can dense typed payload ownership survive repeated replacement and
window eviction without orphan payloads, stale keys or unbounded record growth?
Falsification: full reference parity or owner-slot invariants fail, records exceed
live payloads, or dropping all measured owners leaves requested allocations.

EXP-006 / MISER-010 uses a new private mutable prototype; earlier EXP-004/005
representations and results remain controls, not silently upgraded implementations.
Use swap removal plus owner back-references and repair both payload slots and
row indices. Check all indexable lengths before mutating a replacement. Preserve
original payload types, missingness, scalar widths and row keys.

Compare equivalent inline/sparse mutable indexed row stores on 75 pinned base
packages, repeated four times with synthetic rich/base refresh transitions and
eight resident windows, staging a ninth. Record every post-eviction checkpoint,
retained requested allocation/peak/calls/time and empty/drop outcomes. Full parity
is outside timing; measurements include mutations and checkpoint counter reads.
Owner metadata and retained growth capacity are costs, not assumed free.

This is a row/window harness: no identity, roster, contract or fetched-report maps,
actual repository LRU implementation, native/WASM consumer API or browser acceptance.

Measured: evidence/EXP-006.md. Five pairs / 778,784 upserts per sample / four 75-package sweeps. Final retained requested bytes 7,622,045 inline versus 5,270,941 sparse (-30.85%); all sweep endpoints flat; all post-drop counts zero. Owner/slot/reference parity passes. MISER-010 remains in-progress for actual consumer API/backend/native/WASM gates.
