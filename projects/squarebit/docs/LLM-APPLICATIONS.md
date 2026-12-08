# Squarebit and Large Language Models

Squarebit is potentially relevant to low-precision language-model inference,
but the match is narrower than the phrase "four-bit computing" suggests.
This document separates established quantization practice from hypotheses that
can be tested in the Squarebit reference model.

## First distinction: four states are two bits

A Squarebit has four states and therefore carries exactly two bits of
information. In current LLM terminology:

- **4-bit quantization** normally uses 16 code points per stored index;
- **2-bit quantization** uses four code points and is the capacity-matched
  comparison for one Squarebit;
- two conventional binary cells, one packed INT2 field, one four-level scalar
  cell, and one Squarebit all carry the same two bits before overhead.

QLoRA's NF4 is a 4-bit, 16-code-point data type for normally distributed
weights, so a single Squarebit cannot directly replace one NF4 value
([Dettmers et al., 2023](https://arxiv.org/abs/2305.14314)).

## Where the correspondence is real

### 1. Four-entry weight indices

Extreme post-training quantizers already store approximately two bits per
weight or use compact vector-codebook indices. AQLM uses learned additive
multi-codebook quantization in the two-to-three-bit regime
([Egiazarian et al., 2024](https://arxiv.org/abs/2401.06118)); QuIP# uses
structured vector quantization and a two-bit E8-derived codebook
([Tseng et al., 2024](https://arxiv.org/abs/2402.04396)). These establish the
importance of four-state indices, not a Squarebit hardware advantage.

For a scalar four-entry codebook `C(x,y)`, the most direct Squarebit lowering is

```text
C(x,y) = base + x*dx + y*dy.
```

It exists exactly when

```text
C(0,0) + C(1,1) = C(1,0) + C(0,1).
```

Uniform INT2 is one such separable codebook. An arbitrary four-entry codebook
requires either a lookup or an interaction term:

```text
C(x,y) = base + x*dx + y*dy + x*y*dxy.
```

The research question is therefore not whether Squarebit can store an INT2
index. It can. The question is whether independent axis sensing and conditional
accumulation make the separable decode cheaper than packed-bit extraction or a
four-entry lookup after all movement and accumulation are counted.

### 2. Ternary weights plus a fourth state

BitNet b1.58 uses ternary weights `{-1, 0, 1}` and reports competitive model
quality with substantially reduced arithmetic and memory costs
([Ma et al., 2024](https://arxiv.org/abs/2402.17764)). A Squarebit could encode
the three weights plus one declared state such as an escape/outlier marker.
That fourth state is not free: any side table, branch, error semantics, and
extra fetch must be counted. It is a useful hypothesis, not yet a result.

MatMul-free language models provide further evidence that ternary-weight
architectures can replace much dense multiplication, but do not establish a
two-axis cell mechanism
([Zhu et al., 2025](https://arxiv.org/abs/2406.02528)).

### 3. KV-cache values

KIVI demonstrates that two-bit KV-cache quantization can be useful, and also
shows why layout matters: keys work best with per-channel grouping while values
work best with per-token grouping
([Liu et al., 2024](https://arxiv.org/abs/2402.02750)). A Squarebit can hold one
two-bit K or V quantization index. It cannot hold a two-bit K index and a
two-bit V index simultaneously; that pair has 16 states and requires four bits.

The different K/V grouping directions make Squarebit's existing row/plane view
work relevant as an analogy and workload generator. They do not yet imply that
one coherent dual view is cheaper than two purpose-specific layouts.

### 4. Runtime state and routing metadata

Two-axis cells may also represent paired runtime facts such as resident/dirty,
selected/ready, or routed/complete. Guarded axis updates and full-cell compare
and swap could reduce logical transition steps in cache management or
mixture-of-experts routing. These metadata applications are distinct from
quantized tensor arithmetic and require their own concurrency bakeoff.

## Current assessment

| Candidate use | Fit | Main unresolved cost |
|---|---|---|
| 2-bit weight index | direct capacity match | decode, movement, accumulation |
| separable additive codebook | strongest semantic match | distortion versus unrestricted codebook |
| arbitrary four-entry codebook | storage match only | lookup or `x*y` interaction |
| ternary plus escape | plausible typed encoding | escape frequency and side storage |
| one 2-bit K or V index | direct storage match | quantization grouping and dequantization |
| paired 2-bit K and V indices | does not fit one cell | requires four bits / 16 states |
| routing/cache metadata | plausible state-machine match | contention and physical atomicity |

The near-term Squarebit experiment should be a deterministic codebook and
matrix-vector lowering bakeoff. End-to-end model quality, perplexity, GPU/CPU
speed, energy, and hardware claims remain held until real model tensors,
runtime kernels, and sourced cost coefficients are introduced.

The first trained-weight fitness result is now available in
[SmolLM2 Four-State Codebook-Fitness Result](LLM-TENSOR-FIT-RESULT.md). It finds
that exact parallelogram codebooks are uncommon, while projected-and-reassigned
additive levels add 0.8866 percentage points of squared error per total weight
energy over the optimal unrestricted four-level scalar baseline.

Global joint additive fitting improves that penalty to 0.6138 percentage
points, recovering 30.77% of the projection penalty without eliminating the
constraint cost. The next admitted experiment is the paired
[whole-model quality specification](../specs/LLM-WHOLE-MODEL-QUALITY.md), which
keeps one BF16 Candle owner path and asks whether additive reconstruction is
nondominated across language-model quality and serialized storage.

## First reference result

The WP-SQ-050 Rust reference confirms that uniform INT2 is exactly an
axis-additive Squarebit codebook and that the interaction form reconstructs an
arbitrary four-entry signed codebook when its coefficients are representable.
All 256 two-by-two uniform-index matrices produce identical exact outputs under
lookup, additive, interaction, and packed-INT2 lowerings.

The result does not select a winner. In the retained six-weight arbitrary
fixture, lookup performs six codebook reads. Interaction decode instead performs
12 axis tests, six interaction evaluations, and seven data-dependent coefficient
additions. Both perform six index reads, six activation multiplications, and six
accumulator additions. Physical weights or measured kernels are required to
compare those vectors.

## Grouped dot-product result

WP-SQ-052 applies distributivity across a quantization group. For an additive
codebook it replaces `N` independently reconstructed weight multiplications
with three shared coefficient multiplications over the all-item, X-selected,
and Y-selected activation sums. A nonseparable codebook needs a fourth product
over the X-AND-Y-selected sum.

This is useful low-bit arithmetic, but it is not unique to Squarebit. A
conventional packed two-bit index exposes the same two bitplanes and produces
the identical activation sums, coefficient multiplications, result additions,
and exact dot product. All 256 length-four index vectors agree across direct
lookup, Squarebit-axis factoring, and packed-bitplane factoring. The only
unweighted distinction is two axis tests versus two packed bit extractions per
index. Consequently this wave is a deliberate algorithmic null result for a
Squarebit-specific LLM advantage.
