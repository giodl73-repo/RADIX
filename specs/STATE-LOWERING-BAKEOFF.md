# State Lowering Bakeoff Specification

Status: frozen by WP-SQ-029 and implemented by WP-SQ-030.

## Question

Given identical multidimensional Boolean state, which storage organization
best serves row-local transitions, plane-wide predicates, and sparse state?

This is a software lowering comparison. It does not test a physical Squarebit
device and does not presume one layout wins every workload.

## Required lowerings

The first bakeoff SHALL implement four independent kernel paths:

| Lowering | Stored organization | Expected strength |
|---|---|---|
| packed rows | one `u128` item state per row | guarded local transitions |
| bit planes | one `u128` item mask per dimension | population-wide Boolean masks |
| scalar cells | `[item][dimension]` Booleans | transparent reference control |
| sparse planes | sorted active-item lists per dimension | low-population dimensions |

The bit-plane reference is bounded to at most 128 items. Every lowering stores
exactly the same logical state and MUST produce a canonical `StateMatrix`
result for comparison. Input conversion, output conversion, and fixture
construction occur outside the measured kernel. Kernel code MUST NOT call
another lowering or convert through `StateMatrix` while executing.

## Cost vector

Each trace reports:

- row reads and writes;
- plane-word reads and writes;
- scalar-cell reads and writes;
- sparse membership checks, insertions, and removals;
- Boolean mask operations;
- scalar predicate evaluations;
- relation edges examined;
- selected or advanced items;
- logical snapshot bits when a snapshot is materialized.

These counts are representation-level events, not instructions, cycles,
bytes, energy, or area. Setup and canonical-result conversion are reported as
excluded, not free. No weighted total score is authorized.

## Hallmark A: graph state round

Each item has three dimensions:

```text
0 frontier
1 visited
2 blocked
```

Given directed relation `A[source][destination]`, compute synchronously:

```text
reached[j]       = OR_i(frontier[i] AND A[i][j])
next_frontier[j] = reached[j] AND NOT visited[j] AND NOT blocked[j]
next_visited[j]  = visited[j] OR next_frontier[j]
next_blocked[j]  = blocked[j]
```

The input MUST satisfy `frontier subset-of visited`. The output MUST preserve
that invariant. The dense relation scan examines all `I * I` edges in every
lowering so this first experiment isolates state layout rather than adjacency
layout. Packed adjacency rows and sparse adjacency lists are later controls.

## Hallmark B: workflow claim

Each item has four dimensions:

```text
0 present
1 claimed
2 complete
3 failed
```

For an external selection mask, an item is eligible exactly when:

```text
selected AND present AND NOT (claimed OR complete OR failed)
```

Every eligible item sets `claimed`; no other dimension changes. Report the
number advanced. This workload contrasts per-row guard/update behavior with a
plane-wide eligibility mask.

## Correctness obligations

- all lowerings return bit-identical canonical state and advanced counts;
- graph state is exhaustively checked for a small item population over every
  invariant-valid state and every directed relation;
- workflow state and selection are exhaustively checked for a small population;
- input state is not mutated by a trace function;
- unsupported item counts and invalid graph invariants fail explicitly;
- cost fields unrelated to a lowering remain zero;
- one retained fixture demonstrates a row-favoring access vector and one a
  plane-favoring access vector without collapsing them to a winner.

## Claim boundary

Implemented: four independent Rust kernel paths, canonical output comparison,
bounded exhaustive graph/workflow agreement, invariant rejection, and declared
unweighted representation-event counts.

Hypothesized: exposed Dimbit storage could improve mixed row/plane access after
physical access and conversion costs are known.

Unsupported: runtime or hardware performance, universal layout superiority,
lower information capacity, fewer bugs, atomic batches, or novelty of packed,
bit-sliced, scalar, sparse, graph, or workflow representations.
