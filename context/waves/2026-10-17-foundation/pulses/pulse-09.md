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
