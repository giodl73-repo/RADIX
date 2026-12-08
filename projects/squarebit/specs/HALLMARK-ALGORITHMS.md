# Hallmark Algorithm Specification

Status: frozen for WP-SQ-006A specification review

## Common contract

Each implementation MUST:

- produce the same observable result as its oracle;
- declare symbol order, equality, and mutation semantics;
- emit the vector required by `COST-MODEL.md`;
- include packed binary controls, not only separate-bit controls;
- retain expected null results;
- avoid wall-clock or physical claims in the first trace wave.

## Search suite

### `SEARCH-LINEAR`

- Inputs: absent target, first hit, median hit, last hit, and duplicate-heavy
  data across empty, singleton, small exhaustive, and scaled deterministic
  sizes.
- Oracle: Rust slice position under exact symbol equality.
- Models: `B-SEPARATE`, `B-PACKED`, and `SQ-IDEAL`.
- Metrics: probes, symbol comparisons, loads, cells addressed, branches, and
  logical bytes transferred.
- Preregistered expectation: equal probe count. Any benefit is access or
  metadata cost, not a new search complexity.

### `SEARCH-BINARY`

- Inputs: sorted distributions with present, absent, boundary, and duplicate
  targets.
- Oracle: a conventional binary search under the same declared total order.
- Required notation: the imposed integer or lexicographic order MUST be
  distinguished from the Boolean-lattice partial order.
- Preregistered expectation: representation does not change logarithmic probe
  complexity or comparison count.

### `SEARCH-HASH`

- Inputs: matched load factors, successful and unsuccessful lookups, collision
  families, and metadata-heavy tables.
- Baselines: packed control bytes/bitmaps and established binary metadata
  layouts.
- Candidate primitive: co-resident payload/status or occupancy/generation
  axes with atomic update.
- Required accounting: hash work, probes, metadata reads, cache-line traffic,
  atomic retries, and table rebuild cost.

## Sorting suite

### `SORT-COMPARISON`

- Algorithms: one stable and one unstable comparison sort.
- Oracle: Rust ordering with an explicitly declared total order.
- Metrics: comparisons, moves, loads, stores, temporary storage, and depth.
- Preregistered expectation: Squarebit state count alone changes neither the
  comparison lower bound nor the comparison schedule.

### `SORT-COUNT4`

- Domain: exactly four declared symbols.
- Baselines: packed two-bit counting and a four-counter ordinary binary
  implementation.
- Metrics: classification, counter updates, output writes, and auxiliary state.
- Preregistered expectation: likely tie at logical work; atomic counters or
  sensing may change architectural cost.

### `SORT-RADIX`

- Keys: fixed-width integers at multiple widths and distributions.
- Baselines: radix-2, conventional packed radix-4, and at least one wider radix
  selected by an explicit memory-budget rule.
- Metrics: passes, digit extraction, histogram work, record movement, temporary
  storage, and addressed digit cells.
- Preregistered expectation: a two-bit digit halves passes versus radix-2 but
  ties packed radix-4 logically. `SQ-IDEAL` must beat radix-4 on another named
  resource to qualify as a Squarebit result.

### `SORT-NETWORK`

- Inputs: exhaustive small networks and deterministic larger fixtures.
- Baseline: the same comparator topology over packed binary symbols.
- Metrics: comparator count, network depth, fanout, routing, and symbol moves.
- Candidate primitive: componentwise comparison or swap only if its complete
  semantics and lowering are declared.

## Second-wave suites

| Suite | Candidate use | Strong control |
|---|---|---|
| bitmap/set algebra | two predicate planes per cell | bit-sliced word and SIMD operations |
| graph traversal | frontier/visited co-residence and atomic marking | paired bitsets and packed atomic words |
| finite-state machines | native four-state or guarded-axis transition | two-bit table lookup and word CAS |
| cellular automata | parallel component update | bit-parallel binary simulation |
| reliability-aware algorithms | axis-local error structure | matched coding on binary and scalar four-level cells |

## Squareword complex suite

### `COMPLEX-MUL`

- Operators: `CMUL`, conjugate multiply, `CMAC`, `CSQUARE`, and `NORM2`.
- Numeric modes: wrapping integers, widening integers, and one preregistered
  fixed-point format before floating-point variants.
- Lowerings: direct four-multiply and Gauss three-multiply forms.
- Workloads: isolated operations, complex dot product, FFT butterfly, complex
  rotation, and a small matrix kernel.
- Baselines: ordinary scalar complex arithmetic, packed binary lanes, and SIMD
  complex kernels using the same widths and rounding rules.
- Metrics: real multiplications, additions/subtractions, shuffles, lane
  crossings, intermediate bits, rounding points, loads/stores, depth, and
  error against a widened exact oracle.
- Preregistered expectation: the two-lane representation is convenient but
  does not itself reduce arithmetic. A Squarebit result requires a cheaper
  fused cross-lane datapath or reduced movement under a specified architecture.

## Promotion gate

A suite result is admitted only when all models agree on outputs and the trace
can reproduce hand-worked small cases. An implementation that wins only after
removing packed, SIMD, radix-4, or word-atomic controls is rejected.
