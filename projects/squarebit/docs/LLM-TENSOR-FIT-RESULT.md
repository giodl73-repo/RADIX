# SmolLM2 Four-State Codebook-Fitness Result

Evidence label: **implemented** deterministic reconstruction analysis.

## Corpus custody

The WP-SQ-054 analyzer verified and read the pinned BF16 safetensors source:

```text
model       HuggingFaceTB/SmolLM2-135M
revision    93efa2f097d58c2a74874c7e644dbc9b0cee75a2
file bytes  269060552
SHA-256     80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1
```

It analyzed the predeclared Q, O, MLP-gate, and MLP-down projections in layers
0, 15, and 29. For group sizes 32 and 64, 256 value-independent stratified
groups were selected per tensor-size pair: 6,144 groups and 294,912 weights in
total.

## Aggregate result

| Measure | Result |
|---|---:|
| Median normalized parallelogram residual | 0.080500 |
| P95 normalized residual | 0.285978 |
| Maximum normalized residual | 0.701104 |
| Groups at residual <= `1e-6` | 0.000% |
| Groups at residual <= `1e-3` | 0.895% |
| Groups at residual <= `1e-2` | 6.689% |
| Optimal unrestricted SSE / weight energy | 9.3769% |
| Fixed-projection SSE / weight energy | 10.3567% |
| Projected-and-reassigned SSE / weight energy | 10.2635% |
| Reassigned additive penalty / weight energy | **0.8866 percentage points** |

Exact additive separability is therefore falsified as a typical property of
these fitted groups. Approximate additive fitness remains viable: this simple
projection increases total normalized reconstruction error by 0.008866, about
a 9.5% relative increase over the unrestricted quantizer's reconstruction SSE.

This is an upper bound on the best additive-codebook penalty because WP-SQ-054
projects unrestricted means and then reassigns values; it does not globally
optimize the constrained additive centers and assignments together.

## Group-size sensitivity

| Group | Median residual | Reassigned penalty / energy |
|---:|---:|---:|
| 32 | 0.090450 | 1.0589% |
| 64 | 0.072745 | 0.8006% |

The larger sampled groups fit the additive restriction better under both
measures. This does not establish that group 64 is better for model quality,
because scales, metadata, activation sensitivity, and perplexity are absent.

## Layer and projection sensitivity

| Slice | Reassigned penalty / energy |
|---|---:|
| Layer 0 | 0.9708% |
| Layer 15 | 0.9130% |
| Layer 29 | 0.7623% |
| Q projection | 1.2711% |
| O projection | 0.6039% |
| MLP gate projection | 0.6933% |
| MLP down projection | 0.7927% |

The Q projection is the least compatible tested family, while the O projection
is the most compatible. The three selected layers are an architecture-spanning
sample, not statistical evidence that compatibility improves monotonically
with depth.

## Interpretation

This result supports continuing the LLM investigation: forcing a simple
Squarebit-additive codebook does not catastrophically increase reconstruction
error in this sample. It does not yet show that an additive two-bit model
preserves perplexity, beats ordinary INT2, or runs faster. Ordinary packed
bitplanes retain the same arithmetic, and a globally optimized additive fitter
may improve the reconstruction bound before any model-level evaluation.
