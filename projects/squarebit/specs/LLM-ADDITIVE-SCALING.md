# LLM Exact Additive-Fit Scaling Specification

Status: **implemented and admitted** (`WP-SQ-059` contract, `WP-SQ-060` reference)

## Purpose

Replace the cubic weak-boundary enumeration in
`fit_optimal_additive_levels` with a provably equivalent exact solver that can
serve the frozen whole-model quality experiment.

The existing exhaustive solver remains the correctness oracle. This wave may
change search order and internal representation, but not the objective,
additive cone, deterministic ties, empty-level semantics, selected optimum, or
error behavior.

## Scaling problem

The K5 projection set contains 106,168,320 quantized weights:

| Group size | Groups | Weak partitions per group | Partition evaluations |
|---:|---:|---:|---:|
| 32 | 3,317,760 | 6,545 | 21,714,739,200 |
| 64 | 1,658,880 | 47,905 | 79,468,646,400 |

Direct reuse of the K4 solver therefore requires 101,183,385,600 weak
partition evaluations before inference.

## Frozen objective

For finite values `x[t]`, minimize

```text
sum_t min_k (x[t] - c[k])^2
```

over ordered additive levels

```text
c0 = m - a
c1 = m - b
c2 = m + b
c3 = m + a
a >= b >= 0.
```

Equal-distance ties choose the lowest ordinal. Empty assigned levels are legal.
Candidate ordering remains:

1. lower squared error;
2. lexicographically lower weak boundary triple;
3. `Interior`, `MiddleCoincident`, `PairedCoincident`, then `AllCoincident`.

The returned boundaries and face must match the exhaustive oracle, not only its
SSE, except where deterministic coincident-level normalization below replaces
multiple equivalent weak triples with one canonical triple. The oracle must be
updated to emit the same canonical representation before reference admission.

## Unique-value compression

Sort values and compress equal values into:

```text
value, multiplicity, weighted sum, weighted squared sum
```

Prefix multiplicities, sums, and squared sums must reproduce uncompressed
segment statistics exactly in `f64`. A threshold tie assigns the complete
equal-value bucket to the lower ordinal; no bucket may be split.

Let `u` be the number of unique values. Every search bound is expressed in
`u`, with `u <= n`.

## Nearest-assignment geometry

Define:

```text
q = (a + b) / 2
r = (a - b) / 2
```

so `q >= r >= 0` and the levels are:

```text
m - q - r
m - q + r
m + q - r
m + q + r.
```

For the strict interior, nearest assignments depend only on the three
thresholds:

```text
L = m - q
M = m
R = m + q
```

and therefore satisfy `2*M = L + R`. The current enumeration admits every
weak triple, including triples that no symmetric threshold set can realize.

For a unique-value cut `h`, define its half-open threshold interval:

```text
h = 0:      (-infinity, value[0])
0 < h < u:  [value[h-1], value[h])
h = u:      [value[u-1], +infinity)
```

The half-open convention encodes lower-ordinal tie resolution.

An interior cut triple `(i,j,k)` is realizable exactly when there are
`L in I(i)`, `M in I(j)`, and `R in I(k)` such that:

```text
L <= M <= R
2*M = L + R.
```

Equivalently, the interval intersection `2*I(j) intersect (I(i)+I(k))` is
nonempty under the same open/closed endpoint rules.

## Face-separated exact search

Search the disjoint cone faces independently.

### Interior

- Require `q > r > 0`.
- Enumerate each realizable symmetric three-threshold arrangement cell exactly
  once.
- Recover weighted counts and sums from unique-value prefixes.
- Reuse the existing three-variable normal-equation solve.
- Accept a candidate only when its solved levels are strict interior and its
  nearest assignments reproduce the cell's canonical cuts.

The arrangement contains three families of parallel lines in `(m,q)`:

```text
m - q = value[t]
m     = value[t]
m + q = value[t].
```

An implementation must enumerate the arrangement in `O(u^2)` time and `O(u)`
additional memory. It may use a monotone cut sweep, but may not scan all
`O(u^3)` triples and call the result quadratic.

### Middle coincident

- Require `b = 0` and `a > 0`.
- Levels are `[m-a, m, m, m+a]`.
- Because ties choose the lower ordinal, level 2 is never selected.
- Enumerate the two symmetric nearest thresholds in `O(u^2)`.
- Emit canonical counts `[left, middle, 0, right]` and boundaries
  `[left, left+middle, left+middle]`.

### Paired coincident

- Require `a = b > 0`.
- Levels are `[m-a, m-a, m+a, m+a]`.
- Levels 1 and 3 are never selected.
- Scan the single threshold `m` in `O(u)`.
- Emit canonical counts `[left, 0, right, 0]` and boundaries
  `[left, left, u]`.

### All coincident

- Require `a = b = 0`.
- Evaluate the global weighted mean in `O(1)`.
- Emit canonical counts `[u_weight, 0, 0, 0]` and boundaries `[u, u, u]`
  in uncompressed item coordinates.

## Pruning and bounds

Pruning is optional for correctness and mandatory for the performance result.
Every prune must use a lower bound that cannot exceed the best feasible
additive SSE for the skipped cell.

Admitted bounds:

- exact unconstrained one-, two-, three-, or four-segment SSE for the
  corresponding effective face;
- a completed candidate's exact SSE as the incumbent upper bound;
- interval arithmetic over the fixed cell's quadratic objective.

The existing projected-and-reassigned additive fit is the initial incumbent.
No heuristic upper bound may become a lower bound or proof of optimality.

## Exact unconstrained controls

The current unrestricted four-level fitter also enumerates cubic boundary
triples. WP-SQ-060 may replace it with an established exact 1-D dynamic program
using constant-time segment SSE and deterministic tie recovery.

This control is separable and may use Bellman DP, divide-and-conquer
optimization, or SMAWK when its monotonicity assumptions are tested. Its output
must exactly match the current exhaustive fitter before it becomes the K5
baseline.

Published exact 1-D clustering algorithms are precedent for this unrestricted
control, not proof for the coupled additive solver:

- Wang and Song, *Ckmeans.1d.dp: Optimal k-means Clustering in One Dimension*,
  The R Journal 2011;
- Wu, *On Optimal Quantization by Matrix Searching*, Journal of Algorithms
  1991;
- Gronlund et al., *Fast Exact k-Means, k-Medians and Bregman Divergence
  Clustering in 1D*, 2017.

## Required equivalence controls

Keep the existing exhaustive solver available under a test-only or explicitly
named oracle path.

Require exact face, canonical boundaries, counts, and levels within declared
floating tolerance, plus SSE agreement, for:

- every existing additive and unrestricted fixture;
- every sorted multiset of lengths 4 through 10 over the alphabet
  `{-2,-1,0,1,2}`;
- at least 100,000 deterministic pseudorandom groups split across lengths 32
  and 64;
- all 6,144 frozen K4 SmolLM2 groups;
- offset and positive-scale transformations;
- heavy duplicates, empty assignments, threshold ties, one-sided outliers,
  and every cone face.

The scalable solver must retain the final nearest-reassignment invariant.
Any disagreement fails the wave; no majority, percentile, or tolerance-based
acceptance over groups is allowed.

## Performance gate

Benchmark oracle and scalable solvers in release mode on the same declared
host, single thread, after one warm-up pass.

Report:

- unique counts and arrangement cells by group size;
- candidates solved and pruned by face;
- groups per second, median, p95, and maximum group latency;
- total projected fit time for all 4,976,640 K5 groups;
- peak temporary bytes per group.

WP-SQ-060 advances only if:

- all exact equivalence controls pass;
- the scalable solver is at least 20 times faster than the oracle on the frozen
  6,144 groups;
- projected single-thread K5 fit time is at most 30 minutes;
- no real-data group uses the cubic oracle fallback.

Parallel execution may be measured separately but cannot rescue a failed
single-thread algorithmic gate.

## Failure behavior

Fewer than four values, nonfinite values, count overflow, prefix overflow,
invalid interval endpoints, singular solves, impossible canonical cuts,
nearest-reassignment disagreement, oracle disagreement, and benchmark
counter overflow fail explicitly.

The production solver must not silently fall back to cubic enumeration. A
diagnostic fallback may exist only behind an explicit test or command option
and must be reported.

## Claim boundary

This wave can establish a faster exact mathematical control. It cannot establish
model quality, runtime kernel advantage, hardware efficiency, novelty of
symmetric quantization, or usefulness of a physical Squarebit.

If the exact quadratic target fails its performance gate, K5 remains held. A
later approximate fitter would require a new specification and could not
falsify the additive format when dominated.

## Exit gate for WP-SQ-060

- the face geometry and canonical tie semantics are proved in the wave record;
- scalable and exhaustive outputs agree on every required control;
- the single-thread performance gate passes;
- the K5 evaluator selects the scalable solver without changing its report
  schema or claim boundary;
- no unresolved critical or major role finding;
- all repository validation gates pass.

## WP-SQ-060 disposition

The reference implementation is recorded in
`context/waves/2026-08-10-llm-additive-scaling-reference/`.
`fit_optimal_additive_levels` now uses the unique-compressed,
face-separated symmetric-threshold arrangement search;
`fit_optimal_additive_levels_oracle` retains the cubic weak-boundary owner
only for diagnostics and equivalence controls.

On the declared frozen 6,144-group K4 custody set, the release benchmark
reported exact agreement on every group, no oracle fallback, a 46.1132x
single-thread speedup, and an 11.2690-minute projected single-thread K5 fit.
The implementation therefore passes this specification's exactness and
performance gates. Model-quality, kernel, and hardware claims remain outside
this result.
