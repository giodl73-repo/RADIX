# Multidimensional State Matrix Specification

Status: frozen by WP-SQ-027 and implemented by WP-SQ-028.

## Purpose

This track studies Squarebits directly as state without requiring a numeric
interpretation. For `I` items with `D` independent Boolean state dimensions,
define

\[
S \in \mathbb{B}^{I \times D}, \qquad S[i,d] \in \{0,1\}.
\]

Row `S[i,*]` is one item's `DimBit<D>`. Column `S[*,d]` is one state
dimension across all items. This is an incidence-style state table, not an
implicit numeric matrix and not, by itself, a matrix-multiplication algebra.

## Separated axes

The following objects MUST remain distinct:

| Object | Shape | Meaning |
|---|---:|---|
| local state | `B^D` | the dimensions of one item |
| state matrix | `B^(I x D)` | current state of `I` items |
| item relation | `B^(I x I)` | adjacency, dependency, or influence |
| dimension relation | `B^(D x D)` | declared coupling between state dimensions |
| history | `B^(T x I x D)` | snapshots over discrete time |
| spatial state | `B^(W x H x D)` | item topology plus local dimensions |

An axis label is semantic. Interchanging item, dimension, space, and time is
not valid merely because their extents happen to match.

## Product state and constraints

The storage domain permits all `2^D` row states. A workload MAY define an
allowed-state predicate

\[
C_i : \mathbb{B}^D \rightarrow \mathbb{B}
\]

for each item class. A transition that would violate the applicable predicate
MUST fail without changing state. Constraints distinguish independent flags
from encodings such as one-hot states or finite-state protocols. Unreachable
and invalid combinations MUST NOT be silently treated as useful capacity.

## Transition rule

A guarded local transition is the tuple

```text
(must_be_one, must_be_zero, set, clear, toggle)
```

where every field is a `DimBit<D>` mask.

A row matches when all `must_be_one` dimensions are one and all
`must_be_zero` dimensions are zero. Contradictory guards are invalid. Effect
masks MUST be disjoint. On a match, effects are applied to the same input row
in the order `clear`, `set`, then `toggle`; disjointness makes that order
observationally irrelevant. The result is admitted only if its constraint
holds.

Invalid rules are rejected during typed rule construction. Applying a valid
rule to a valid item returns one of:

- `applied(before, after)`;
- `guard_mismatch(observed)`;
- `constraint_violation(candidate)`;
- `not_selected(observed)` in a bulk round.

An invalid item or dimension is a typed operation error. No failed outcome or
typed error changes state.

## Collection operations

The reference model SHALL support these semantic classes:

1. read or replace one row;
2. project one dimension as an item-selection plane;
3. select rows by a Boolean item mask;
4. apply a guarded transition to one row;
5. apply one rule to a selected set using snapshot-round semantics;
6. reduce a dimension plane with `any`, `all`, and population count;
7. evaluate a declared item relation against a selected dimension plane.

Bulk application reads every source from the same immutable input snapshot
and produces a new state matrix plus per-item outcomes. In-place scheduling is
a separate operation and MUST declare its item order. Results from the two
schedules MUST NOT be assumed equivalent.

## Relations and propagation

For a declared Boolean item relation `A`, propagation MAY use an explicitly
named Boolean-semiring operation:

\[
p'_j = \bigvee_i (p_i \land A_{ij}).
\]

This means existential neighbor propagation for one selected dimension plane.
It does not make arithmetic matrix multiplication the default meaning of
`StateMatrix`. Direction, self-edge policy, and boundary behavior MUST be
declared.

A relation computes observations or proposed inputs. It does not mutate a
destination dimension unless a named transition rule consumes that result.

## Atomicity boundary

- A local row transition MAY be implemented atomically if all `D` dimensions
  share one declared atomic storage and update boundary.
- Independent atomic cells do not imply row atomicity.
- Atomic rows do not imply atomic multi-row or whole-matrix updates.
- A snapshot-round semantic model does not imply a hardware transaction.
- Batch atomicity requires a separate protocol such as versioning, locking,
  transactional memory, or immutable snapshot publication.

The first Rust model is deterministic and single-threaded. It models semantic
all-or-nothing outcomes, not hardware linearizability.

## Storage lowerings and controls

One mathematical state matrix has several legitimate lowerings:

| Lowering | Organization | Expected strength |
|---|---|---|
| array of packed rows | one ordinary word per item | row-local transitions and CAS |
| structure of bit planes | one bitset per dimension | bulk column predicates and SIMD |
| scalar Boolean table | one Boolean per cell | clarity control |
| Squarebit/Dimbit rows | exposed product-state cells | hypothesized row coherence |
| sparse component store | store only present dimensions | sparse populations |

The strongest applicable ordinary packed-word, bitset/SIMD, sparse, and
database/bitmap controls are mandatory. A comparison against only individual
Boolean loads or writes is insufficient.

## Cost vector

Traces SHALL count, without invented physical weights:

- row and dimension-plane reads;
- full-row, partial-dimension, and plane writes;
- Boolean operations and population reductions;
- guard checks, failed rules, and constraint checks;
- item-relation edges inspected or bitset operations;
- snapshots, temporaries, and copied logical bits;
- synchronization, retries, and version checks when modeled;
- schedule rounds and critical dependency depth.

Equivalent logical capacity is always `I * D` bits. A state-matrix layout does
not create information capacity.

## First hallmark workloads

1. graph frontier/visited/blocked state;
2. work slot `present/claimed/complete/failed` state;
3. cache or replica `present/valid/dirty/conflicted` state;
4. resource readiness and failure propagation over a dependency graph;
5. synchronous cellular state over a spatial topology;
6. entity/component presence and lifecycle queries.

Each workload MUST identify invalid combinations, local transitions, bulk
queries, topology, schedule, and the strongest control representation.

## Verification obligations

The bounded Rust reference implemented by WP-SQ-028 MUST:

- exhaustively test rule application for small `D`;
- prove by enumeration that failed rules preserve the input;
- compare row-packed, plane-packed, and scalar-table outputs;
- include a fixture where snapshot and in-place schedules intentionally differ;
- test constraint rejection and contradictory rule rejection;
- avoid allocation-size overflow and reject zero-size dimensions;
- retain traces for negative and tied comparisons.

## Claim boundary

Established: product Boolean state, Boolean relations, synchronous state
updates, finite-state transition systems, and bit-parallel representations.

Implemented: typed row state; deterministic constraints; guarded local and
selected snapshot transitions; row, scalar-table, and plane views; plane
reductions; directed existential propagation; explicit in-place schedules; and
unweighted logical traces.

Hypothesized: a physical Dimbit row can make useful row transitions or mixed
row/plane access cheaper than the strongest binary lowering.

Unsupported by this specification: novelty of multidimensional state,
super-binary information capacity, fewer software bugs, whole-matrix
atomicity, or physical area/energy/latency advantage.
