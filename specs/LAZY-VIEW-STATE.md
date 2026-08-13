# Lazy State View Specification

Status: frozen by WP-SQ-033 and implemented by WP-SQ-034.

## Question

Can demand-materialized opposite-orientation slices retain most mixed row/plane
read benefit while avoiding the fixed `2 * I * D` representation of eager dual
storage?

## Policies

### Row-primary

- authoritative store: all `I` rows;
- secondary cache: zero or more individual `I`-bit planes;
- a row read is direct;
- a plane miss scans all rows and materializes only that plane;
- a row replacement invalidates cached planes whose item bits changed;
- a plane replacement updates all rows and write-allocates that supplied plane.

### Plane-primary

- authoritative store: all `D` planes;
- secondary cache: zero or more individual `D`-bit rows;
- a plane read is direct;
- a row miss scans all planes and materializes only that row;
- a plane replacement invalidates cached rows whose dimension bits changed;
- a row replacement updates all planes and write-allocates that supplied row.

Unchanged cached slices remain valid. There is no capacity limit or eviction in
the first model, so a fully populated cache reaches the eager-dual `2ID`
representation bound.

## Operation and validation contract

The operation and observation language is exactly `StateViewOperation` and
`StateViewObservation` from the dual-view specification. The complete program
MUST pass the same item, dimension, mask, and 128-item checks before execution.
Program order is strict. Semantic method completion is not a hardware
transaction or crash-consistency claim.

## Storage accounting

The trace reports initial, peak, and final representation bits:

```text
initial = I * D
row-primary current = I * D + cached_plane_count * I
plane-primary current = I * D + cached_row_count * D
```

It also reports primary/cache row and plane reads/writes together with bit
extractions/insertions, cache hits, misses, read fills, write allocations,
invalidations, observations, and validated operations. Verification and
canonical conversion remain explicit exclusions.

These are unweighted representation events, not time, instructions, memory
bytes, energy, area, or a physical cache design.

## Verification obligations

- both lazy policies match the canonical oracle and existing eager/single-view
  observations and final state;
- all two-item/two-dimension initial states and valid operation pairs are
  exhaustive;
- a repeated secondary read produces one miss/fill followed by a hit;
- primary writes invalidate only cached slices whose values changed;
- opposite-oriented writes allocate a clean supplied cache slice;
- phase fixtures retain initial, peak, and final representation bits;
- invalid programs produce no trace.

## Claim boundary

Implemented: deterministic row-primary and plane-primary lazy traces, granular
clean-slice caches, prevalidation, ordered observations, per-operation cache
consistency checks, and unweighted occupancy/cache events.

Hypothesized: mixed workloads with locality may occupy less than eager dual
storage while avoiding repeated full opposite-view reconstruction.

Unsupported: optimal replacement, automatic policy selection, bounded-cache
performance, hardware coherence or atomicity, crash safety, runtime or physical
advantage, reduced defects, extra capacity, or cache/materialized-view novelty.
