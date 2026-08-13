# LLM Whole-Model Quality Specification

Status: **specified** (`WP-SQ-057`)

## Purpose

Test whether groupwise additive four-state weight reconstruction preserves
whole-model language-model quality well enough to justify a later measured
kernel experiment.

The unchanged BF16 SmolLM2 model remains the owner system. This wave contributes
only deterministic, capacity-matched weight reconstructions around the same
model, tokenizer, corpus, execution path, and scored token positions.

This is a quality and serialized-weight-accounting experiment. It does not
measure runtime, throughput, energy, device behavior, task accuracy, or
generation quality.

## Falsifiable thesis

For at least one frozen group size, the globally optimal additive four-level
format may occupy a nondominated point across:

- token-weighted negative log-likelihood;
- perplexity;
- divergence from BF16 logits;
- BF16 top-token agreement; and
- serialized weight plus metadata bits.

The scalar additive LLM path is falsified for this experiment if it is strictly
dominated at both group sizes by a capacity-matched conventional control.
Falsification does not apply to multidimensional state, GF(4), topology,
atomicity, or other Squarebit tracks.

## Frozen artifacts

All payloads remain under ignored `target/research/`. The evaluator performs no
network access and verifies byte length and SHA-256 before parsing.

### Model

| Field | Value |
|---|---|
| Repository | `HuggingFaceTB/SmolLM2-135M` |
| Revision | `93efa2f097d58c2a74874c7e644dbc9b0cee75a2` |
| License | Apache-2.0 |
| Weights | `model.safetensors`, 269,060,552 bytes |
| Weights SHA-256 | `80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1` |
| Config | `config.json`, 704 bytes |
| Config SHA-256 | `1d556eab73b69c7f11f64c557a2f9c6f440bd4c6b89bb2584a6b498c92603843` |

The architecture is the pinned 30-layer Llama-family configuration: hidden
size 576, intermediate size 1,536, nine attention heads, three key/value heads,
vocabulary size 49,152, context limit 8,192, BF16 source weights, and tied token
embedding/output weights.

### Tokenizer

The primary tokenizer artifact is:

| File | Bytes | SHA-256 |
|---|---:|---|
| `tokenizer.json` | 2,104,556 | `9ca9acddb6525a194ec8ac7a87f24fbba7232a9a15ffa1af0c1224fcd888e47c` |

Supporting pinned artifacts are recorded in
`docs/LLM-QUALITY-SOURCE.md`. Tokenization uses `tokenizer.json` without adding
BOS, EOS, padding, or chat-template tokens. Token IDs outside `0..49152` fail.

### Evaluation corpus

| Field | Value |
|---|---|
| Repository | `Salesforce/wikitext` |
| Revision | `b08601e04326c79dfdd32d625aee71d232d685c3` |
| Configuration | `wikitext-2-raw-v1` |
| Split | `test` |
| File | `test-00000-of-00001.parquet` |
| Bytes | 732,610 |
| SHA-256 | `5f1bea067869d04849c0f975a2b29c4ff47d867f484f5010ea5e861eab246d91` |
| Declared licenses | CC BY-SA 3.0 and GFDL |

Read the `text` column in physical row order. Join all 4,358 rows with exactly
two line-feed bytes between adjacent rows, preserving empty strings and every
byte within each decoded UTF-8 value. No Unicode normalization, trimming,
filtering, or outcome-dependent exclusion is permitted.

## Owner execution path

The reference must use the pinned `candle-transformers = 0.11.0` Llama model as
the authoritative forward path, `tokenizers = 0.23.1` for the pinned tokenizer,
and `parquet = 59.2.0` for the frozen corpus file. Exact direct dependencies and
their transitive resolution are retained in `Cargo.lock`.

Squarebit must not introduce a second Transformer implementation. Quantized
variants reconstruct complete tensors before model construction and then use
the same Candle model, device, dtype policy, attention path, and scoring code as
the BF16 owner.

The first reference is CPU-only, disables flash attention and the KV cache, and
uses one sequence per batch. Candle CPU matrix multiplication does not support
BF16, so the common `VarBuilder` exactly upcasts BF16 weight values to `f32`
before execution. This is the same declared arithmetic path for the owner and
every reconstructed variant. It is a deterministic quality control, not a
performance benchmark or a claim about native BF16 execution.

## Token positions

Tokenize the complete joined test text once. Partition the token stream into
contiguous nonoverlapping blocks of 2,048 tokens starting at token zero. Drop
the final incomplete block and report its token count.

For each complete block, positions `0..2046` predict tokens `1..2047`. The first
token in every block supplies context but is not scored. Every model variant
uses the identical token IDs, blocks, and scored positions.

The denominator is the exact number of scored target tokens:

```text
complete_blocks * 2047
```

No sliding overlap, BOS insertion, cross-block state, generated token, prompt
formatting, or selective retry is allowed.

## Quantized tensors

Quantize every Transformer projection matrix in all 30 layers:

- `self_attn.q_proj.weight`;
- `self_attn.k_proj.weight`;
- `self_attn.v_proj.weight`;
- `self_attn.o_proj.weight`;
- `mlp.gate_proj.weight`;
- `mlp.up_proj.weight`;
- `mlp.down_proj.weight`.

This is 210 matrices. Groups are contiguous within each serialized matrix row
and never cross row boundaries. Evaluate group sizes 32 and 64 independently.

Retain token embeddings, the tied output projection, every RMS normalization
weight, and all nonmatrix state in source BF16. No bias, exception table,
outlier channel, activation scale, calibration pass, mixed group size, or
outcome-selected higher precision is permitted.

## Model variants

### BF16 owner

Load the immutable source weights without reconstruction. This is the quality
and logit reference.

### Uniform affine INT2

For each group, let `minimum` and `maximum` be the finite source extrema.

```text
scale = (maximum - minimum) / 3
level[k] = minimum + scale*k, k in 0..3
```

Assign each weight to its nearest level; exact ties choose the lower ordinal.
If all values are equal, use ordinal zero, that value as the reconstruction,
and zero scale. This is the conventional deterministic round-to-nearest
capacity control, not a claim of optimal affine fitting.

### Unrestricted four-level

Use the globally optimal four-cluster scalar fitter from
`LLM-TENSOR-FIT.md`, applied to every complete group. Four nonempty ordered
clusters and lexicographic boundary tie-breaking remain unchanged.

### Globally optimal additive four-level

Use `fit_optimal_additive_levels` under
`LLM-ADDITIVE-OPTIMUM.md`, including weak boundaries, unused reconstruction
levels, all additive-cone faces, and nearest-reassignment verification.

### Uniform affine INT4 sanity control

At group size 64, repeat the uniform affine rule with 16 levels. This control
must improve or tie group reconstruction SSE relative to uniform INT2 within
floating-point tolerance. It is not capacity matched and cannot establish a
Squarebit advantage.

## Reconstruction and arithmetic

Convert BF16 source weights to `f32`, fit with `f64` accumulation where the
existing fitters require it, reconstruct to finite `f32`, then cast reconstructed
model tensors to BF16. The Candle CPU owner path exactly upcasts both source
BF16 values and reconstructed BF16 values to `f32` for common execution. The
same nonquantized weights and runtime arithmetic are used for every variant.
The additive fitter's nearest-reassignment proof remains an `f64` invariant;
the adapter's reconstructed-SSE comparison permits only a declared
`32 * f32::EPSILON * max(1, group_energy)` conversion tolerance.

Any digest mismatch, unsupported tensor, missing group, nonfinite value,
arithmetic overflow, failed fitter invariant, shape mismatch, or unsupported
model configuration terminates the run before a result report is accepted.

## Metrics

For every scored position, accumulate in `f64`:

1. target-token negative log-likelihood from the model logits;
2. Jensen-Shannon divergence between the BF16 and candidate softmax
   distributions;
3. whether the candidate argmax token equals the BF16 argmax token.

Report:

- raw summed negative log-likelihood and exact token denominator;
- mean negative log-likelihood and `exp(mean_nll)` perplexity;
- absolute and relative perplexity change from BF16;
- mean and maximum per-position Jensen-Shannon divergence;
- BF16 top-token agreement count and fraction;
- per-block negative log-likelihood and agreement;
- quantized tensor count, source weights, group count, and reconstruction SSE;
- serialized index, metadata, retained-BF16, and total bits.

Softmax and log-sum-exp use a numerically stable maximum subtraction. NaN,
infinity, a zero denominator, or a probability outside its valid tolerance is
a hard failure. Aggregate ratios use raw sums, never means of block ratios.

## Serialized accounting

Count ideal payload bits without byte-alignment discounts:

| Variant | Index bits per quantized weight | Metadata per group |
|---|---:|---:|
| Uniform affine INT2 | 2 | two `f32` values: 64 bits |
| Unrestricted four-level | 2 | four `f32` levels: 128 bits |
| Optimal additive four-level | 2 | `m`, `a`, and `b` as `f32`: 96 bits |
| Uniform affine INT4 | 4 | two `f32` values: 64 bits |

Retained BF16 tensors cost 16 bits per weight. Report tensor headers, shape
metadata, alignment, and executable representation separately when present;
they may not be silently omitted from a runtime or file-size claim. This wave
does not serialize a deployable checkpoint.

## Baseline validity gates

Before quantized results are admitted:

- two independent loads of the BF16 owner must produce identical token IDs,
  exact argmax tokens, equal target-token counts, mean-NLL difference at most
  `1e-7`, and maximum corresponding-logit absolute difference at most `1e-5`;
- a reconstruction-disabled adapter path must match the direct BF16 owner under
  the same tolerances;
- a hand-sized deterministic Llama fixture must test causal masking, position
  indexing, tied output weights, target shifting, and NLL accumulation;
- uniform INT4 group SSE must not exceed uniform INT2 group SSE beyond
  `1e-9 * max(1, group_energy)`;
- unrestricted four-level group SSE must not exceed optimal additive group SSE,
  which must not exceed the earlier projection control when evaluated on the
  same values;
- all variants must score exactly the same positions.

## Decision rule

Compare variants separately at group sizes 32 and 64. Candidate `A` strictly
dominates candidate `B` when:

- `A` has no greater mean NLL;
- `A` has no greater mean Jensen-Shannon divergence;
- `A` has no lower BF16 top-token agreement;
- `A` has no greater serialized total bits; and
- at least one comparison is strict beyond `1e-12`.

Uniform INT4 is excluded from the capacity-matched dominance set.

If additive four-level is dominated by either uniform INT2 or unrestricted
four-level at both group sizes, the scalar additive LLM format does not advance
to kernel work on quality-and-storage evidence from this corpus. If it remains
nondominated, it becomes eligible for a separately specified K7 kernel
bakeoff; it does not receive a runtime or hardware claim.

## Required controls

- exact artifact byte counts and digests;
- deterministic corpus row order, joining, tokenization, and block manifest;
- synthetic constant, tied, additive, nonadditive, and outlier groups;
- all additive active-set faces and unused-level behavior;
- all 210 tensor names and expected shapes;
- group-size divisibility and row-boundary preservation;
- tied embedding/output retention;
- exact paired target positions;
- stable softmax, NLL, Jensen-Shannon, and argmax fixtures;
- metadata and retained-BF16 accounting;
- malformed Parquet, tokenizer, config, safetensors, and report rejection;
- repeated-run determinism.

## Method precedents and boundaries

- The prior Squarebit tensor waves provide immutable model custody, exact
  groupwise fitters, fail-closed invariants, and raw-sum aggregation.
- The Squarebit view-policy work provides the nondominance rule instead of an
  unsourced scalar utility score.
- GPTQ establishes WikiText-2 raw text joined with `"\n\n"` and 2,048-token
  perplexity blocks as a reproducible quantization control.
- AWQ demonstrates that activation-aware fitting is a different experiment;
  calibration and protected channels remain outside this baseline.
- Candle supplies the working Rust Llama owner path; Squarebit does not absorb
  model architecture ownership.

WikiText-2 is one English language-modeling corpus and SmolLM2-135M is one
small model. A favorable result is evidence for this frozen pair, not broad
task quality, generation behavior, deployment safety, or model-family
generality.

## Exit gate for WP-SQ-058

- all executable evaluation and model adaptation are Rust;
- every artifact, token position, tensor, group, and denominator is frozen;
- BF16 owner reproduction and all quality controls pass;
- every capacity-matched result and metadata cost is retained;
- no unresolved critical or major role finding;
- all repository validation gates pass.
