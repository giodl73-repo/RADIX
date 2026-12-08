# Bounded Lazy View Specification

Status: frozen by WP-SQ-035 and implemented by WP-SQ-036.

## Question

How does a finite secondary-view cache behave when row/plane locality exceeds
its capacity, and can eviction be separated cleanly from write invalidation?

## Policy

Both row-primary cached planes and plane-primary cached rows use a declared
capacity measured in complete secondary slices. Capacity zero is a no-retention
control. Capacity above the number of possible secondary slices is invalid.

The first replacement policy is deterministic least-recently-used (LRU):

- a secondary read hit refreshes that slice's recency;
- a read miss reconstructs the requested slice;
- if capacity is zero, the reconstructed value satisfies the read and is
  bypassed rather than stored;
- if a positive cache is full, the least recently accessed slice is evicted
  before the new slice is filled;
- ties are resolved by the smaller slice index;
- an opposite-oriented write uses the same capacity rule and write-allocates
  its supplied slice;
- updating an already cached supplied slice refreshes it without allocation;
- primary writes invalidate only cached slices whose underlying bits changed.

Eviction, invalidation, and bypass are different events. Eviction is caused by
capacity, invalidation by a primary write, and bypass by zero capacity.

## Operation, coherence, and validation

The admitted `StateViewOperation`/`StateViewObservation` language and complete
prevalidation rules remain unchanged. Capacity is validated before execution.
Every retained slice MUST match primary state after every operation. Semantic
completion is not a hardware atomicity or crash-consistency claim.

## Cost and occupancy

In addition to the lazy-view event vector, report:

- declared cache capacity in slices;
- cache evictions;
- zero-capacity bypasses;
- cached write updates;
- initial, peak, and final representation bits.

Peak representation is bounded by:

```text
row-primary   ID + capacity * I
plane-primary ID + capacity * D
```

These are unweighted deterministic events, not runtime, miss latency,
instructions, bytes, energy, area, or a physical cache hierarchy.

## Verification obligations

- capacities from zero through the complete secondary-view size match eager
  observations/final state over every bounded operation pair;
- capacity zero produces misses and bypasses but no fills or retained bits;
- a retained trace distinguishes reuse hits from LRU thrashing;
- deterministic eviction order is asserted explicitly;
- invalidation and eviction counters never substitute for one another;
- write allocation obeys capacity and LRU;
- occupancy never exceeds its exact capacity bound;
- invalid capacity/program input returns no trace.

## Claim boundary

Implemented: deterministic capacity-bounded row/plane-primary LRU traces,
zero-capacity bypass, exact occupancy, full prevalidation, and unweighted
hit/miss/fill/update/eviction/invalidation events.

Hypothesized: phase locality with a small working set can approach eager read
behavior below eager storage, while oversized working sets expose thrashing.

Unsupported: LRU optimality, automatic capacity/orientation selection,
real-workload performance, hardware cache equivalence, atomicity, crash safety,
physical advantage, reduced defects, extra capacity, or replacement novelty.
