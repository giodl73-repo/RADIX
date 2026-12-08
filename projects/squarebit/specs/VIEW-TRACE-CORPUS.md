# View Trace Corpus and Pareto Specification

Status: frozen by WP-SQ-039 and implemented by WP-SQ-040.

## Question

Can arbitrary row/plane programs be replayed as a provenance-bearing corpus and
compared without collapsing unlike costs into an unsourced scalar score?

## Corpus contract

A corpus has a nonempty corpus ID, schema version `1`, and one or more trace
records. Each trace record has:

- a unique nonempty trace ID;
- an origin: `Synthetic`, `Captured`, or `Transcribed`;
- a nonempty source locator or generator descriptor;
- a canonical initial `StateMatrix<I,D>`;
- a nonempty ordered `StateViewOperation<D>` program.

Origin is custody metadata, not evidence that a trace is representative,
independent, correctly transcribed, or physically measured. The initial state
and complete program remain part of the admitted input. Invalid metadata,
duplicate IDs, unsupported schema versions, or invalid programs reject the
complete corpus analysis before candidate output.

## Candidate matrix and semantics

Each record is replayed across both orientations, LRU and FIFO, and every legal
complete-slice capacity. Every candidate MUST match eager-dual observations and
final state before contributing to aggregation. Candidate identity is the typed
triple `(orientation, replacement, capacity)`.

## Objectives

Pareto analysis requires a nonempty caller-supplied ordered list of unique
objectives. Each objective pairs one `BoundedViewCost` metric with `Minimize` or
`Maximize`. Supported metrics are representation bits; row/plane reads and
writes; bit extraction/insertion; cache hits, misses, fills, allocations,
updates, evictions, invalidations, and bypasses.

The direction is never inferred. In particular, a cache hit is not silently
treated as either benefit or cost. Fixed semantic counters and configuration
labels are excluded from objective metrics.

Each metric is summed exactly across traces in `u128`; arithmetic overflow
fails the analysis rather than saturating. Per-trace event vectors remain
available through replay and are not replaced by aggregate totals.

## Dominance and frontier

Candidate `A` dominates `B` exactly when `A` is no worse than `B` for every
declared objective and strictly better for at least one, respecting each
declared direction. Equal vectors do not dominate one another. The analysis
reports all nondominated candidate keys and aggregate objective totals in
deterministic candidate order.

Pareto membership is conditional on this corpus, objective list, model, and
cold-start semantics. It is not a winner, rank, recommendation, probability,
or automatic selector.

## Verification obligations

- malformed corpus metadata and invalid late operations emit no analysis;
- trace IDs are unique and schema version is exact;
- every arbitrary-program candidate matches eager semantics;
- aggregation includes every trace exactly once and retains deterministic keys;
- objective order and directions are preserved;
- empty or duplicate objective lists fail before replay;
- exact hand vectors exercise minimize, maximize, ties, and strict dominance;
- dominated candidates are excluded and equal candidates remain together;
- reordering trace records cannot change totals or frontier membership;
- generated workload bakeoffs remain exact wrappers over arbitrary-program
  bakeoff behavior.

## Claim boundary

Established: trace replay, provenance metadata, multiobjective dominance, and
Pareto frontiers are conventional experimental methods.

Implemented: typed in-memory corpus custody, arbitrary-program candidate
replay, exact aggregation, and explicit-objective Pareto analysis.

Unsupported: corpus representativeness, source authenticity, automatic policy
selection, prediction, cross-validation, scalar utility, physical weights,
runtime, hardware equivalence, atomicity, persistence, device advantage,
security, reduced defects, or novelty.
