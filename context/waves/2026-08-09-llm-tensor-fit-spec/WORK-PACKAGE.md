# WP-SQ-053: real-tensor codebook-fitness specification

## Objective

Freeze model custody, tensors, grouping, sampling, optimal unrestricted fit,
Squarebit projection, aggregates, controls, and interpretation before code.

## In scope

- pinned trained BF16 safetensors source and digest;
- 12 declared projection tensors at layers 0/15/29;
- row-local groups of 32 and 64 with deterministic stratified sampling;
- unrestricted four-level SSE optimum and weighted additive projection;
- reconstruction residuals, penalties, and complete provenance.

## Out of scope

- globally optimal constrained additive quantization;
- whole-model quantization, perplexity, tasks, or generation;
- runtime kernels, hardware, security, or novelty.

## Exit gate

- no value-dependent tensor or group selection;
- baseline and projection claims are accurately scoped;
- raw weights remain ignored and digest-verified;
- no unresolved critical or major role finding.
