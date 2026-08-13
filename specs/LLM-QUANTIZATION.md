# LLM Four-State Quantization Specification

Status: **implemented** (`WP-SQ-049`, `WP-SQ-050`)

## Purpose

Define a capacity-matched, deterministic bakeoff for using Squarebits as
four-state LLM weight indices. This specification admits a Rust reference wave;
it does not claim LLM quality or hardware performance.

## Terminology and capacity

- `four-state`: one Squarebit, two information bits, four indices;
- `2-bit quantization`: the capacity-matched conventional representation;
- `4-bit quantization`: 16 indices and two Squarebits, not one;
- `codebook`: an ordered mapping from `(x,y)` to a signed reconstruction value;
- `activation`: a signed input multiplied by a reconstructed weight;
- `accumulator`: a wider signed sum that must use checked arithmetic.

No report may call one Squarebit a four-bit weight.

## Required codebook families

The reference must model these semantic families independently:

1. **Unrestricted LUT**: four explicitly supplied signed entries.
2. **Axis-additive**: `base + x*dx + y*dy`.
3. **Axis-interaction**: `base + x*dx + y*dy + x*y*dxy`.
4. **Uniform INT2 control**: an explicitly ordered affine four-level subset.

An unrestricted codebook is axis-additive exactly when
`c00 + c11 == c10 + c01`, using checked widened arithmetic. Every unrestricted
four-entry codebook must have an exact axis-interaction decomposition when the
derived coefficients are representable.

Codebook ordering is semantic. Integer ordinal order, Gray order, and arbitrary
learned order must not be silently exchanged.

## Matrix-vector lowering

Given a matrix of Squarebit indices and a signed activation vector, every
lowering must reconstruct the same declared codebook values and return the same
checked wide accumulator or the same typed failure.

The required lowerings are:

- four-entry lookup;
- axis-additive conditional accumulation;
- axis-interaction conditional accumulation;
- packed two-bit ordinal extraction for the uniform control.

Trace fields must keep at least index reads, bit/axis tests, lookup reads,
activation multiplications, conditional additions, interaction evaluations,
and accumulator additions separate. Counts are unweighted. No trace count may
be described as time, energy, gate depth, or silicon area.

## Required controls

- exhaustive four-state reconstruction for every admitted codebook;
- exact rejection of a non-parallelogram codebook by axis-additive decoding;
- exact interaction decomposition for positive and negative fixtures;
- exhaustive small matrix-vector equivalence across compatible lowerings;
- zero, negative, and checked-overflow fixtures;
- explicit proof that one Squarebit cannot contain two independent two-bit K/V
  indices;
- an accounting control showing that packed INT2 and Squarebit both consume two
  information bits per weight before metadata and alignment overhead.

## Evidence and interpretation

The implementation may establish algebraic equivalence and deterministic
unweighted trace counts. It may hypothesize that independent axis access could
change physical decode cost. It must not infer model accuracy, perplexity,
throughput, latency, energy, memory footprint, or fabrication advantage.

## Deferred work

- fitting codebooks to real, versioned model tensors;
- comparing reconstruction error and downstream perplexity on held-out data;
- group scales, zero points, outlier channels, and side metadata;
- KV-cache streaming and K/V-specific grouping;
- ternary-plus-escape and sparse side tables;
- optimized CPU/GPU kernels and compiler lowering;
- physical Squarebit arrays, sensing, writes, error, and endurance.

## Exit gate for WP-SQ-050

- all code is Rust;
- all required lowerings agree semantically or reject incompatibility explicitly;
- every count has a stable denominator and no physical unit;
- negative and overflow results remain visible;
- no unresolved critical or major role finding;
- all repository validation gates pass.
