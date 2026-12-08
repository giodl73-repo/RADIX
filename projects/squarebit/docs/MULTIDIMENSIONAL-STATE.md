# Multidimensional State

One major Squarebit interpretation need not be a number. It can be the state
of an item with several independently meaningful Boolean dimensions.

```text
                         state dimensions
                    ready owned dirty failed
item 0                 1     0     1      0
item 1                 1     1     0      0
item 2                 0     0     0      1
```

This table is `S[item, dimension]`. Across a row, it answers “what is true of
this item?” Down a column, it answers “which items have this property?” Both
views are useful, and they favor different physical and software layouts.

## The important decomposition

There are at least four independent structures:

- local dimensions describe one item;
- the item axis describes a population;
- a topology or relation describes which items affect which others;
- time describes a succession of snapshots.

A spatial system may therefore look like `state[x, y, dimension]`; its history
looks like `state[time, x, y, dimension]`. A graph uses a separate adjacency
relation rather than pretending its item axis is physical space.

That separation prevents a common category error. The rectangular state table
is called a matrix because of its shape, but ordinary arithmetic matrix
multiplication has no automatic meaning. Boolean-semiring propagation is
useful only when selected explicitly for a declared relation.

## Why state deserves a dedicated research track

Numeric interpretations immediately add carry, overflow, order, scale,
rounding, and unit rules. State transitions can remain local and Boolean:

```text
if ready=1 and failed=0:
    set claimed
    clear ready
```

An exposed product-state cell might apply that guard and effect coherently to
one item. Meanwhile the same data supports plane-wide questions such as “find
all dirty items” or “does any dependency have failed?” This row/column duality
is the useful architectural hypothesis.

It is not free. Packed ordinary words are already excellent at row-local
operations, and bit-sliced/SIMD layouts are excellent at column-wide ones.
Squarebit must be compared with both, including the cost of transposition,
routing, sensing, synchronization, and invalid-state handling.

## Product states are not always valid states

`D` dimensions permit `2^D` combinations, but a workload may allow fewer. For
example, `complete && claimed` may be valid while `complete && ready` is not.
The model therefore needs an explicit constraint or transition system. More
representable combinations are not beneficial when they are illegal.

This is also where verification becomes attractive. Small local state spaces
can be exhaustively checked, while the global population still faces the
well-known state-explosion problem. Symbolic model checking already represents
sets and transition relations with Boolean functions; that is prior art and a
useful control, not a Squarebit invention. See McMillan's original
[symbolic-model-checking thesis](https://mcmil.net/thesis.html) and the earlier
[finite-state model-checking work](https://doi.org/10.1145/5397.5399).

## Time and scheduling matter

In a synchronous round every next row is computed from the same old snapshot.
In an in-place schedule, a later item can observe an earlier item's new state.
Those are different systems even if they use the same rule and initial table.
Cellular automata and Boolean networks make this distinction familiar; the
Squarebit model must record it rather than bury it in iteration order.

## How this complements the numeric work

The existing modes remain first-class parallel investigations:

- `SquareWord` interprets dimensions as numeric lanes;
- complex arithmetic gives the lanes coupled numeric meaning;
- `GF(4)` gives each two-dimensional cell field semantics;
- tagged quantities interpret one plane as payload and another as descriptor;
- state matrices leave dimensions as independently named predicates.

The state-track experiment is whether one representation can preserve useful
row coherence without surrendering efficient plane operations. Its formal
contract is [the state-matrix specification](../specs/STATE-MATRICES.md).

The first Rust reference now implements item rows, scalar and plane views,
deterministic state constraints, guarded transitions, snapshot rounds, directed
relations, and explicit in-place propagation. Its control-view agreement is a
semantic result only; independent packed-row, bitset/SIMD, and sparse
performance lowerings remain a later bakeoff.

That first lowering bakeoff now exists for two opposing kernels. A graph round
propagates `frontier/visited/blocked` state and a workflow round conditionally
sets `claimed` within `present/claimed/complete/failed` state. Packed rows,
bit planes, scalar cells, and sparse planes execute independent kernel paths
and agree exhaustively for the bounded fixtures. Their event vectors expose an
access tradeoff but do not yet supply time, energy, area, or a universal
winner.

## Keeping both orientations

The next reference compares row-only, plane-only, and eager row-plus-plane
storage under the same ordered access program. Eager dual storage makes both
reads direct, but stores `2 * I * D` representation bits and updates every
changed counterpart on a write. A single-view store keeps `I * D` bits and
reconstructs the opposite orientation. Exhaustive two-operation programs show
semantic equivalence and coherent eager updates; their access and write vectors
remain workload-dependent and unweighted.

A lazy middle ground now keeps one orientation authoritative and caches only
requested opposite-view slices. Repeated secondary reads amortize one
reconstruction into later direct hits; changed primary writes invalidate only
affected cached slices. Cache occupancy grows from `ID` representation bits
toward the eager `2ID` bound, so locality—not magic compression—is the possible
benefit.

The bounded follow-up adds finite slice capacity and deterministic LRU. A
zero-capacity cache reconstructs and bypasses every secondary read. A working
set within capacity produces hits; an alternating working set larger than
capacity thrashes. Eviction, write invalidation, and bypass remain separate
events, and representation occupancy cannot exceed the declared slice bound.

The next control admits deterministic LRU and FIFO plus seven cold workload
families. A complete bakeoff retains both orientations, every legal capacity,
and the full unweighted event vector. The exact `A B A C A` pressure fixture
favors LRU at capacity two, while capacity zero ties exactly. These are
conditional model results, not an automatic-policy or runtime claim.

Arbitrary view traces can now be grouped into a versioned in-memory corpus with
unique IDs, origin labels, source locators, initial state, and complete ordered
programs. The analyzer uses checked totals and explicitly directed objectives
to compute strict Pareto frontiers. This improves evidence custody and exposes
tradeoffs; it does not authenticate sources, establish representativeness, or
recommend a policy.

Canonical text-v1 serialization now makes those typed corpora exchangeable.
The parser validates exact matrix shape, declared structure, state values,
addresses, masks, and independent resource ceilings before returning a corpus.
Canonical bytes improve reproducibility but do not authenticate where a trace
came from or whether its workload distribution matters outside the corpus.

A first static selector makes that distribution dependence executable. Under
cache-miss loss, a plane-trained policy ties the plane holdout optimum but
incurs nine extra misses on an equally sized row-scan holdout; reversing the
split reverses the failure. The result supports workload-conditioned layout
research while falsifying a universal fixed-orientation policy for these
controls.

The next selector uses a trace's row/plane operation mix before execution. It
chooses separately trained policies for observed row-dominant, balanced, and
plane-dominant classes. This removes the synthetic mixed-distribution miss gap
but cannot choose an unseen class and falls back to the static policy. Any
physical design would still have to pay classification, policy metadata, and
orientation-switching costs that this logical model does not count.

Those omitted controls now have an abstract ordered assessment. Every trace is
charged for classification, and changes in orientation, replacement, and
capacity are counted independently from the globally static starting key. The
feature gain survives only below the declared break-even surface; sequence
order can reverse the result. Coefficients still lack physical units and do not
model migration of a live matrix between representations.
