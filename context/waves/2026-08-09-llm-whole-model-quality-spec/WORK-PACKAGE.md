# WP-SQ-057: whole-model quality specification

## Objective

Freeze the owner inference path, immutable model/tokenizer/corpus custody,
weight-only variants, paired token positions, metrics, serialized accounting,
validity gates, and falsification rule before whole-model code.

## In scope

- unchanged BF16 SmolLM2-135M through one Rust Candle Llama path;
- all 210 Transformer projection matrices at group sizes 32 and 64;
- uniform INT2, unrestricted four-level, optimal additive four-level, and an
  INT4 sanity control;
- teacher-forced WikiText-2 NLL, perplexity, BF16-logit divergence, top-token
  agreement, and ideal serialized bits;
- a capacity-matched Pareto decision rather than an unsourced scalar score.

## Out of scope

- activation-aware fitting or calibration data;
- generated text, downstream tasks, or safety evaluation;
- optimized kernels, throughput, latency, energy, or devices;
- changing model architecture, tokenizer, corpus, or retained tensor policy.

## Deletion target

Replace the vague proposition that low weight SSE might preserve model quality
with one bounded paired result. If additive reconstruction is dominated at both
group sizes, stop treating scalar additive LLM quantization as a justified
kernel candidate for this model/corpus pair.

## Exit gate

- every source byte, token position, tensor, group, metric, and denominator is
  frozen;
- the BF16 owner remains authoritative;
- activation-aware and runtime work remain separate;
- no unresolved critical or major role finding.
