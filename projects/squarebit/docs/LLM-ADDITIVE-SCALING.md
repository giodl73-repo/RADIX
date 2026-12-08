# Exact Additive-Fit Scaling

The whole-model quality experiment exposed a computational boundary in the
K4 proof method. Exact weak-boundary enumeration was appropriate for 6,144
sampled groups, but not for 4,976,640 whole-model groups.

## Current and proposed search

| Method | Exact for Squarebit constraint? | Complexity per group | Role |
|---|---|---:|---|
| Weak boundary triples plus all cone faces | yes | `O(n^3)` | Current oracle |
| Standard exact 1-D k-means DP | no, centers are uncoupled | `O(k*n^2)` or better | Unrestricted lower bound/control |
| Lloyd or alternating constrained fitting | no global proof | outcome-dependent | Excluded from the exact wave |
| Generic ILP/branch-and-bound k-means | exact in broader settings | unsuitable overhead | Negative precedent |
| Face-separated symmetric-threshold arrangement | yes | `O(u^2)` search, `O(u)` temporary memory | WP-SQ-060 production owner |

Here `u` is the number of unique values in one group.

## Why ordinary 1-D dynamic programming is insufficient

Exact 1-D k-means decomposes into independent segment costs. The additive
Squarebit levels are coupled through one `m`, `a`, and `b`, so the cost of the
last segment cannot be added independently to an earlier optimum. Published
Monge, divide-and-conquer, and SMAWK results therefore apply to the unrestricted
control, not automatically to the additive objective.

## Geometry that removes impossible triples

Writing:

```text
q = (a+b)/2
r = (a-b)/2
```

shows that strict-interior nearest assignments depend on:

```text
m-q, m, m+q.
```

The three thresholds are symmetric. Most weak boundary triples considered by
the cubic oracle cannot arise from such thresholds. The production exact
solver enumerates cells in the arrangement of:

```text
m-q = value
m   = value
m+q = value
```

and retains the existing closed-form active-face solves.

Coincident faces simplify further under the project's lower-ordinal tie rule:

- middle-coincident has three effective levels;
- paired-coincident has two effective levels;
- all-coincident has one effective level.

## Implemented arrangement enumeration

For unique cuts `i <= k`, the possible middle cuts form one contiguous range.
Its endpoints follow directly from the half-open threshold intervals:

```text
first j = count(value <= midpoint(lower(i), lower(k)))
last  j = count(value <  midpoint(upper(i), upper(k)))
```

The implementation advances both endpoint counters monotonically while `k`
increases for each `i`; it does not rescan all middle cuts. It then visits only
the realizable `j` range. Each emitted triple is one sign cell of the
arrangement of the `3u` threshold lines. A generic line-arrangement bound,
`1 + 3u(3u+1)/2`, bounds the emitted cells and is enforced as a fail-closed
runtime invariant. Preprocessing reads `n` values into an ordered unique map;
the search is `O(u^2)` and its retained temporary state is `O(u)`.

Each cell first receives the exact unconstrained segment SSE as a lower bound.
A rounding allowance is subtracted before pruning, so the bound cannot exclude
a feasible additive optimum. The initial incumbent is the earlier
projected-and-reassigned construction over the compressed unrestricted
partition when feasible, otherwise the all-coincident mean. Pruning never
invokes the oracle.

The faces remain disjoint:

- interior enumerates the realizable `(i,j,k)` arrangement cells;
- middle-coincident enumerates `(left,right)` and emits
  `[left,middle,0,right]`;
- paired-coincident scans one cut and emits `[left,0,right,0]`;
- all-coincident emits `[n,0,0,0]`.

Every solved candidate must reproduce its enumerated half-open cuts. Returned
boundaries are uncompressed item ordinals, equal-value buckets are never
split, and coincident levels use the lower ordinal.

All prefix, normal-equation, candidate-SSE, pruning, tie, and reassignment
tolerance arithmetic is performed after subtracting the finite midpoint of the
input range. Levels and the midpoint are rebased only after the optimum is
selected. This keeps the exact search and its fail-closed invariant unchanged
under large common offsets instead of scaling tolerances by raw tensor energy.

## Independent controls

`fit_optimal_additive_levels_oracle` retains the cubic weak-boundary owner as
an explicitly named diagnostic API. Production never calls it. The
unrestricted four-level control now uses exact Bellman dynamic programming
with constant-time segment SSE and lexicographic tie recovery;
`fit_four_levels_oracle` retains its cubic owner.

The reference controls cover:

- all existing fixtures;
- all 2,947 sorted multisets of lengths 4 through 10 over
  `{-2,-1,0,1,2}`;
- 100,000 deterministic random length-32/64 groups;
- offset and positive-scale transformations, duplicates, empty assignments,
  threshold ties, outliers, and every face search;
- all 6,144 frozen K4 groups from the digest-verified SmolLM2 artifact.

Face, canonical boundaries, counts, levels, SSE, and nearest reassignment must
agree for every oracle comparison.

## Release benchmark

The ignored raw report is generated by:

```powershell
cargo run --release --bin llm_additive_scaling_report -- `
  target/research/smollm2-135m/model.safetensors `
  target/research/llm-additive-scaling/frozen-k4-report.txt
```

Declared Windows x86-64 host, one thread, one warm-up pass:

| Metric | Oracle | Scalable |
|---|---:|---:|
| Groups/second, all 6,144 | 128.948 | 5,946.22 |
| Median latency | 2.9944 ms | 0.2185 ms |
| p95 latency | 14.8910 ms | 0.2863 ms |
| Maximum latency | 22.1802 ms | 0.7146 ms |

The measured speedup was **46.1132x**. The group-size-weighted single-thread
projection for all 4,976,640 K5 groups was **676.138 seconds
(11.2690 minutes)**. Peak accounted temporary-storage upper bounds were 5,656
bytes for length 32 and 11,288 bytes for length 64. Exact agreement was
6,144/6,144 and oracle fallback was zero. WP-SQ-060 is admitted.

## Evidence boundary

No verified published algorithm was found for this exact coupled four-level
family. The quadratic solver is therefore a Squarebit proof obligation, not an
application of standard k-means DP by citation.

The exhaustive implementation remains available as the diagnostic oracle.
The broad synthetic, all-frozen-group, and release-mode performance gates have
passed, so the scalable solver owns the production and whole-model paths.

## Primary precedents

- Haizhou Wang and Mingzhou Song,
  [Ckmeans.1d.dp: Optimal k-means Clustering in One Dimension](https://journal.r-project.org/articles/RJ-2011-015/),
  *The R Journal*, 2011.
- Xiaolin Wu, *On Optimal Quantization by Matrix Searching*, *Journal of
  Algorithms*, 1991.
- Allan Gronlund et al.,
  [Fast Exact k-Means, k-Medians and Bregman Divergence Clustering in 1D](https://arxiv.org/abs/1701.07204),
  2017.
- [`Ckmeans.1d.dp`](https://github.com/cran/Ckmeans.1d.dp) and
  [`kmeans1d`](https://github.com/dstein64/kmeans1d) provide public exact
  unconstrained implementations.
