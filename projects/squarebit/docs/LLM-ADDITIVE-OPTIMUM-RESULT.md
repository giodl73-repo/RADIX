# SmolLM2 Globally Optimal Additive-Codebook Result

Evidence state: **implemented**

## Result

Global joint fitting materially improves the additive Squarebit codebook on
the frozen SmolLM2-135M sample, but it does not eliminate the constraint cost.

| Four-level fit | SSE / weight energy | Penalty over unrestricted |
|---|---:|---:|
| Unrestricted global optimum | 9.37695% | — |
| Projected, then nearest reassigned | 10.26352% | 0.88657 points |
| Globally optimal additive | 9.99071% | 0.61377 points |

Joint constrained optimization recovers **30.77%** of the earlier
projected-and-reassigned penalty. Its total SSE is `1,034.312590002`, between
the unrestricted `970.7709031131` and projected/reassigned
`1,062.555514343`, over total sampled weight energy `10,352.73971344`.

## Frozen paired sample

The source, digest, tensor selection, grouping, and ordinals are unchanged
from the prior result:

- `HuggingFaceTB/SmolLM2-135M` at revision
  `93efa2f097d58c2a74874c7e644dbc9b0cee75a2`;
- `model.safetensors`, SHA-256
  `80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1`;
- 12 tensors, group sizes 32 and 64, 256 stratified row-local groups per
  tensor-size pair;
- 6,144 groups and 294,912 BF16 weights total.

No group was selected, removed, or added after observing fit quality.

## Breakdown

| Partition | Optimal additive penalty / energy | Recovery from projected/reassigned penalty |
|---|---:|---:|
| Group size 32 | 0.70369% | 33.55% |
| Group size 64 | 0.56891% | 28.94% |
| Layer 0 | 0.70896% | 26.97% |
| Layer 15 | 0.61090% | 33.09% |
| Layer 29 | 0.50772% | 33.40% |
| `q_proj` | 0.80991% | 36.28% |
| `o_proj` | 0.46910% | 22.32% |
| `gate_proj` | 0.49921% | 27.99% |
| `down_proj` | 0.58163% | 26.63% |

Every selected solution was on the strict interior `a > b > 0`; none used the
`b=0`, `a=b`, or all-coincident face. Synthetic controls nevertheless exercise
all faces.

## Important proof correction

The first fail-closed real-data run rejected the original nonempty-cluster
enumeration. With constrained, coupled codebook levels, a global optimum may
leave a distinct reconstruction level unused. The final solver therefore
enumerates all weak boundaries `0 <= i <= j <= k <= n`, including empty
assignment clusters. The nearest-reassignment invariant then passed for all
6,144 groups. This correction was made before accepting or reporting results.

## Interpretation

The result supports the narrower proposition that trained weight groups can be
fit more faithfully by jointly optimizing an additive two-axis codebook than
by projecting an unrestricted codebook afterward. The remaining 0.6138-point
energy-normalized penalty is real in this sample.

This is not a perplexity, generation-quality, kernel-speed, memory, energy,
area, or device result. The next meaningful control is whole-model
quantization with activation-aware scaling and a frozen perplexity/task
protocol; hardware claims remain held until a costed kernel bakeoff exists.

## Reproduction

The ignored raw report is
`target/research/smollm2-135m/report-v2.txt`. Reproduce it with:

```powershell
cargo run --release --bin llm_tensor_fit -- `
  target/research/smollm2-135m/model.safetensors `
  target/research/smollm2-135m/report-v2.txt
```
