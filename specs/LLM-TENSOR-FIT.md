# LLM Real-Tensor Codebook-Fitness Specification

Status: **implemented** (`WP-SQ-053`, `WP-SQ-054`)

## Purpose

Measure how much reconstruction error is added when optimal unrestricted
four-level scalar codebooks are projected onto Squarebit's additive
parallelogram, using a frozen sample of trained LLM weights.

This wave measures weight reconstruction only. It does not measure perplexity,
downstream accuracy, runtime, or hardware efficiency.

## Frozen source

| Field | Value |
|---|---|
| Repository | `HuggingFaceTB/SmolLM2-135M` |
| Revision | `93efa2f097d58c2a74874c7e644dbc9b0cee75a2` |
| File | `model.safetensors` |
| File SHA-256 | `80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1` |
| File size | `269 MB` as reported by the host |
| Dtype | BF16 |
| License | Apache-2.0 |

The model is a trained text-generation model, not a random test fixture. Raw
weights are research inputs and must remain under ignored `target/` storage;
they are not committed to this repository.

## Frozen tensors and groups

Use layers `0`, `15`, and `29`. In each layer analyze:

- `self_attn.q_proj.weight`;
- `self_attn.o_proj.weight`;
- `mlp.gate_proj.weight`;
- `mlp.down_proj.weight`.

Groups are contiguous within one serialized matrix row and never cross row
boundaries. Analyze group sizes 32 and 64. Both divide the relevant input
dimensions (576 or 1536).

For each tensor and group size, let `G` be the complete row-group count. Select
256 stratified ordinal positions
`floor(k * (G - 1) / 255)` for `k = 0..255`. Duplicate positions, if a future
tensor has fewer than 256 groups, are analyzed once and reported explicitly.
No value-dependent sampling is permitted.

## Unrestricted four-level baseline

For each sampled group:

1. convert BF16 values exactly to `f32`, then to `f64` for accumulation;
2. sort values by numeric value with original position as the tie-breaker;
3. find the global minimum squared error over four nonempty contiguous 1-D
   clusters by exhaustive three-boundary enumeration;
4. use each cluster mean as its reconstruction level.

The unrestricted result is the strongest scalar four-level baseline under
unweighted groupwise squared reconstruction error. Ties choose the
lexicographically smallest boundary triple.

## Squarebit additive projection

Order the four unrestricted means from low to high and assign them to
`00, 10, 01, 11`. Additive separability requires

```text
c00 + c11 - c10 - c01 = 0.
```

Project the four means onto this constraint using cluster counts as squared
error weights. Report:

- normalized separability residual:
  `abs(c00+c11-c10-c01) / max(c11-c00, smallest-positive-f64)`;
- unrestricted SSE;
- fixed-assignment projected SSE;
- nearest-level reassigned SSE under the projected levels;
- projection penalty divided by original group energy;
- reassigned penalty divided by original group energy.

Projection is not claimed to be the globally optimal additive four-level
quantizer. That stronger constrained optimization remains a later control.

## Aggregation and provenance

Report per tensor and group size plus a complete aggregate:

- groups and weights analyzed;
- mean, median, p95, and maximum normalized residual;
- fractions at or below `1e-6`, `1e-3`, and `1e-2`;
- summed unrestricted, projected, and reassigned SSE;
- summed group energy and normalized penalties;
- source identity, revision, file digest, tensor names, shapes, dtype, group
  sizes, sample ordinals, and tool version.

Median and p95 use the nearest-rank rule: sorted index
`ceil(percentile * group_count) - 1`.

Aggregates must be computed from raw sums where applicable, not by averaging
per-group ratios. NaN, infinity, unsupported dtype, invalid shape, truncated
file, digest mismatch, empty cluster, and arithmetic overflow fail explicitly.

## Required controls

- exact synthetic separable levels with zero projection penalty;
- asymmetric nonseparable levels with positive penalty;
- global four-cluster optimum checked against a brute-force fixture;
- tie-breaking and repeated-value groups;
- fixed-assignment projected SSE not below unrestricted SSE;
- reassigned SSE not above fixed-assignment projected SSE;
- deterministic stratified sample positions and row-boundary preservation;
- malformed metadata, unsupported dtype, digest mismatch, and nonfinite input.

## Interpretation boundary

Low residual or penalty would support the hypothesis that trained LLM weight
groups often tolerate an additive four-state codebook. It would not establish
model quality or Squarebit hardware advantage. High penalty would falsify this
particular projected-codebook fit for the sampled tensors and group sizes, not
all dimensional encodings.

## Exit gate for WP-SQ-054

- all ingestion, fitting, and analysis code is Rust;
- source digest and selection are reproduced in the report;
- conventional unrestricted fitting remains the primary baseline;
- projection is not mislabeled globally optimal;
- no unresolved critical or major role finding;
- all repository validation gates pass.
