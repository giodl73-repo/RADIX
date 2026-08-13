# View Workload and Replacement-Policy Specification

Status: frozen by WP-SQ-037 and implemented by WP-SQ-038.

## Question

Across declared mixed row/plane access families, how do orientation, complete-
slice capacity, and conventional deterministic replacement policy change the
unweighted event vector?

This wave is a control experiment over redundant materialization. It does not
change the canonical `StateMatrix<I,D>` semantics or its `ID` information bits.

## Replacement policies

The admitted policies are:

- `Lru`: replacement order follows the most recent read hit, fill, write
  allocation, or cached opposite-write update;
- `Fifo`: replacement order follows fill or write-allocation time; hits and
  cached opposite-write updates do not refresh the order.

Both policies evict the retained slice with the smallest policy timestamp and
then the smaller slice index. Primary writes still invalidate every retained
secondary slice whose canonical bits changed. Capacity-zero bypass is policy
independent. Existing `trace_bounded_view_program` remains an LRU compatibility
entry point; an explicitly named entry point selects either policy.

## Declared workload families

Every generated program is cold-started and deterministic. `cycles` is a
strictly positive repetition count.

| Family | Program for each cycle | Intended control |
|---|---|---|
| `RowScan` | read rows `0..I` | row-primary affinity; plane-primary secondary scan |
| `PlaneScan` | read planes `0..D` | plane-primary affinity; row-primary secondary scan |
| `RowHotSet(k)` | read rows `0..k`, then row `0` | retained row reuse after a working-set traversal |
| `PlaneHotSet(k)` | read planes `0..k`, then plane `0` | retained plane reuse after a working-set traversal |
| `AlternatingViews` | read row `c mod I`, then plane `c mod D` | mixed-orientation control |
| `WriteInvalidation` | read plane `c mod D`, replace row `c mod I` with a declared alternating value, then reread that plane | distinguish invalidation/refill from eviction |
| `PhaseShift` | one complete row scan followed by one complete plane scan | phase-dependent preference control |

Hot-set size MUST be within the addressed axis and nonzero. The write fixture's
replacement value is derived only from cycle and shape, fits `D`, and is part
of the reproducible workload definition.

## Bakeoff matrix

For a workload, evaluate both primary orientations, both replacement policies,
and every legal complete-slice capacity from zero through the orientation's
full secondary view. Each candidate retains its complete `BoundedViewCost` and
semantic trace. No unlike events are summed into a score.

Duplicated policy results at capacity zero or without replacement pressure are
required null controls, not records to discard.

## Verification obligations

- every candidate matches eager-dual observations and final canonical state;
- the legacy bounded entry point exactly matches explicit LRU;
- FIFO hits do not refresh order while LRU hits do;
- write invalidation remains distinct from replacement eviction under both
  policies;
- generated programs are exact, deterministic, valid, and reject invalid
  cycle/hot-set parameters without partial output;
- row/plane scans expose their expected primary-orientation direct-read counts;
- at least one reuse fixture distinguishes FIFO from LRU and at least one
  fixture retains a policy tie;
- all legal capacities retain exact occupancy and representation bounds.

## Claim boundary

Established: LRU, FIFO, working-set scans, phase shifts, and cache traces are
conventional experimental controls.

Implemented: deterministic workload generation, explicit LRU/FIFO bounded
traces, and the complete unweighted candidate matrix.

Hypothesized: access locality can create orientation- and capacity-dependent
Pareto tradeoffs, and replacement policy matters only under reuse plus
replacement pressure.

Unsupported: a universal winner, weighted ranking, automatic or learned
selection, representative real-world frequency, wall-clock speed, generated
instructions, hardware-cache equivalence, atomicity, persistence, device or
physical advantage, reduced defects, security, or replacement novelty.
