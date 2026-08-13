# WP-SQ-060: exact additive-fit scaling reference

## Objective

Delete production dependence on cubic weak-boundary enumeration without
changing the frozen additive objective, lower-ordinal tie semantics, canonical
coincident faces, selected optimum, or whole-model report schema.

## Delivered

- ordered unique-value compression without splitting equal-value buckets;
- an `O(u^2)` symmetric-threshold arrangement search with a fail-closed
  line-arrangement cell bound and `O(u)` retained temporary state;
- disjoint `Interior`, `MiddleCoincident`, `PairedCoincident`, and
  `AllCoincident` searches with canonical item-coordinate boundaries/counts;
- conservative exact-segment lower-bound pruning and a feasible projected
  incumbent, with no oracle fallback;
- public production, instrumented, and explicitly named exhaustive-oracle
  APIs;
- exact unrestricted one-dimensional Bellman DP plus its cubic owner oracle;
- all small multiset, 100,000 deterministic random, transformation,
  duplicate/tie/outlier/empty-assignment, face, and frozen K4 controls;
- a release single-thread benchmark/report CLI with separate synthetic-held
  mode and no real-data fallback;
- unchanged whole-model report schema and claim boundary.

## Proof invariant

For fixed outer cuts `i <= k`, realizable middle cuts are exactly the
contiguous cut intervals intersecting the midpoint interval
`(I(i)+I(k))/2`. Both range endpoints move monotonically as `k` advances.
The implementation therefore performs `O(u)` endpoint movement for each
`i` and emits only arrangement cells. Every accepted normal-equation solution
must reproduce its emitted half-open cuts under lower-ordinal nearest
assignment. The four face searches partition `a >= b >= 0`.

The exhaustive oracle independently scans every weak unique-boundary triple
and all active faces, canonicalizes nearest assignments, and never appears in
the production call graph.

Optimization arithmetic is centered on the finite input-range midpoint and
rebased after selection. Candidate comparison, pruning allowance, and nearest
reassignment therefore use translation-invariant residual scale rather than
raw offset-dominated energy.

## Equivalence evidence

| Control | Exact comparisons |
|---|---:|
| Sorted multisets, lengths 4..10 over five values | 2,947 |
| Deterministic random groups, lengths 32/64 | 100,000 |
| Frozen digest-verified K4 groups | 6,144 |

All comparisons require exact face, canonical boundaries, and counts; levels,
SSE, and nearest reassignment use the declared floating tolerance. Existing
fixtures and transformation/adversarial controls also pass. The unrestricted
DP matches its exhaustive owner.

## Performance evidence

Release mode, Windows x86-64 Intel Family 6 Model 151 host, single thread,
one full warm-up pass, same 6,144 frozen groups:

| Metric | Cubic oracle | Scalable |
|---|---:|---:|
| Groups/second | 128.948 | 5,946.22 |
| Median latency | 2.9944 ms | 0.2185 ms |
| p95 latency | 14.8910 ms | 0.2863 ms |
| Maximum latency | 22.1802 ms | 0.7146 ms |

- speedup: **46.1132x**;
- projected K5 single-thread fit: **676.138 seconds / 11.2690 minutes**;
- peak temporary-byte upper bound: **5,656** at length 32 and **11,288** at
  length 64;
- exact frozen agreement: **6,144/6,144**;
- real-data oracle fallback: **0**.

The 20x speedup and 30-minute projection gates pass.

## Admission

**Admitted.** Production and whole-model paths use the scalable exact solver.
The result establishes fitter equivalence and scalability only. It does not
establish model quality, kernel performance, hardware efficiency, novelty, or
a physical Squarebit advantage.
