# Invariants

| ID | Property | Enforcement | Evidence status |
|---|---|---|---|
| I01 | Every generated field, missing bit, and row order survives both representations | exhaustive configuration grid in lib tests; report checker rebuilds row parity | executable |
| I02 | Slot indices cannot wrap or refer outside private storage | checked <=1M rows, checked u32 conversion, private slots; edge tests | executable |
| I03 | Reports identify scope, config, source, platform, build, order, and raw samples | strict report schema and semantic validator | executable; not independent attestation |
| I04 | Referenced task/spec artifacts stay within repository | canonical reference checks and path rejection tests | executable; no defense against concurrent hostile filesystem mutation |
| I05 | Tracker Markdown matches typed task data | deterministic renderer and check command | executable |
| I06 | Synthetic native results never certify a consumer memory budget | README, case study, review | human review |
| I07 | Allocator forwards valid System contracts without allocation in instrumentation | isolated binary module; forwarding review and allocation-count tests | reviewed/tested; no allocator-internal transient peak coverage |

The current lab measures direct construction. Migration from a resident baseline,
serialization, process startup, and teardown are outside EXP-001 measurements.

EXP-006 adds private mutable-store checks: dense payload records must bijectively
match row slots and owner indices; swap removal repairs both directions; keyed
lookups match rows after relocation; season/type eviction leaves no matching key.
Full-reference transition tests and measured post-drop zero requested bytes cover
the bounded harness, not production roster/LRU/engine behavior.
