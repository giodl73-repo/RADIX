# Pulse 10: common borrowed API over mutable typed storage

Question: can the lazy borrowed API read the mutable dense owner tables directly,
without cloning whole rows, and preserve query projections through refresh,
relocation and window eviction?
Falsification: borrowed field/JSON/query results diverge, removed keys remain
borrowable, owner-slot invariants fail, or a no-output borrowed traversal allocates.

EXP-007 / MISER-010 connects the existing private read enum and query functions to
EXP-006's mutable tables. Test all-75 base/synthetic-rich lifecycle transitions and
six states of actual cached realtime/TOI first-eight data. Compare inline direct,
mutable eager and mutable lazy query paths with fresh forward/reverse triplets.
Record any enum-size growth, construction/churn allocations and query scratch.
All private prototype visibility remains confined to adapter modules. Actual
IceLines catalog/query/public APIs and production storage remain unchanged.
