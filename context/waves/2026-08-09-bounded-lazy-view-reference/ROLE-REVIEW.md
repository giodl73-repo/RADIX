# WP-SQ-036 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/bounded_view.rs`, `tests/bounded_view.rs`,
`specs/BOUNDED-LAZY-VIEW.md`, and the WP-SQ-036 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Capacity and replacement affect only materialization; all policies remain eager-equivalent in state and observations. |
| Information Theory Auditor | pass | Occupancy bounds redundant representation and never changes `ID` information. |
| Computer Architecture Realist | pass | Capacity-zero bypass, LRU events, slice widths, occupancy, and excluded verification are visible without hardware claims. |
| Device Physics Reviewer | defer | Tags, LRU metadata, cache ports, comparators, arrays, routing, and physical weights remain absent. |
| Experimental Methodologist | pass | 38,400 exhaustive traces and explicit reuse/thrashing phases discriminate finite-cache behavior. |
| Prior-Art & Novelty Auditor | pass | LRU and bounded caches remain conventional controls with no novelty promotion. |
| Reliability Steward | pass | Retained slices and occupancy are checked after every operation; invalid capacity/programs execute nothing. |
| Algorithm Researcher | pass | The phase fixtures isolate working-set size versus capacity and preserve the null universal-policy result. |
| ISA & Compiler Designer | defer | Abstract LRU events do not establish generated instructions or target cache behavior. |
| Notation & Semantics Editor | pass | Eviction, invalidation, bypass, allocation, cached update, consistency check, and occupancy check are distinct. |
| Benchmark Numeracy Checker | pass | Row/plane slice widths translate capacity to exact initial/peak/final representation bits. |
| Research Integrity & Provenance | pass | Cold deterministic phases, conventional LRU, and held optimality remain explicit. |
| Fault & Security Boundary | defer | Adversarial thrashing, timing leakage, races, crashes, and dirty recovery remain outside scope. |
| Library Maintainer | pass | The safe isolated module reuses admitted types, validates before shifts/execution, and preserves existing APIs. |
| Research Panel | pass | The reference closes the unbounded-cache weakness and leaves policy selection as a genuinely separate problem. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| BVR-001 | major | Capacity zero might accidentally fill or retain a cache slice. | Closed: reads and opposite writes bypass; fills, allocations, evictions, and retained bits remain zero. |
| BVR-002 | major | Cache eviction and write invalidation could be conflated. | Closed: separate causes, paths, counters, and fixtures verify each independently. |
| BVR-003 | major | LRU order could vary across executions. | Closed: operation index is recency and `(timestamp,index)` ordering makes victim selection deterministic. |
| BVR-004 | major | Opposite writes could overrun capacity. | Closed: they bypass at zero, update an existing slice, or evict before a new allocation. |
| BVR-005 | major | A per-operation capacity validation count was mislabeled. | Closed: configuration capacity is checked once before execution; after-operation instrumentation is named `occupancy_checks`. |
| BVR-006 | minor | A cached supplied write could be counted as a new allocation. | Closed: `cached_write_updates` is separate and refreshes LRU recency. |

## Fixed point

WP-SQ-036 is admitted. There are no unresolved critical or major findings.
A next wave may compare replacement policies or use declared long workload
families before attempting automatic selection. Concurrency, atomicity, crash
consistency, runtime, physical performance, reduced-defect, and novelty claims
remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (119 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
