# OXIGEN Product Plan

## Thesis

Make useful correctness properties easier to express in native Rust systems.
Determine whether those improvements warrant new syntax through matched
maintenance tasks, not source-line counts alone.

## Candidate order

1. Validated values that retain invariants through construction and deserialization.
2. Consuming state transitions with explicit failure and resource ownership.
3. Parent-owned tasks with cancellation, joining, and explicit detachment.
4. Effects/capabilities only after trusted native boundaries are defined.

RUNE descriptors, Codeprints compatibility, CRAFT generation infrastructure,
and FERRIS build evidence are integration candidates, not new OXIGEN ownership.

## Delivery sequence

| Stage | Outcome | Status |
|---|---|---|
| Foundation | Scope, roles, doctrine, license, traceability, and standalone doc checks | Current |
| Matched Rust baselines | Freeze tasks, independent oracles, models/toolchains, and acceptance thresholds | Pending |
| Checked-value and state experiments | Compare direct Rust, enhanced Rust, and minimal syntax | Pending |
| Lifecycle experiment | Test actual task teardown and explicit runtime costs | Conditional |
| Boundary decision | Retain library, extend prototype, narrow, or stop | Pending |

## Non-goals

No Rust replacement, new borrow checker, GC, VM, blanket schema generator, IDE,
package registry, orchestration platform, or automatic consumer migration.
No claim that annotations prove invariants, generated tests prove their own
generator, or memory safety guarantees task termination.

## Adoption

No consumer is committed. SCENARIUM, METIS-CORE, and later runtime owners are
candidate task sources only. Preserve native debugging and an ejection path.
The maintainer must see total edit, review, setup, build, runtime, and migration
cost before accepting syntax. See [DESIGN](docs/vtrace/DESIGN.md).
