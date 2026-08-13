# WP-SQ-054: real-tensor codebook-fitness reference

## Objective

Implement digest-verified Rust ingestion, deterministic fitting, Squarebit
projection, frozen sampling, and aggregate reconstruction reporting.

## Delivered

- maintained Rust safetensors/BF16/SHA-256 dependencies pinned directly;
- global ordered four-cluster SSE fitter with deterministic ties;
- weighted parallelogram projection and nearest-level reassignment;
- pinned 269,060,552-byte trained model input with verified digest;
- 6,144 sampled groups spanning 294,912 weights;
- per tensor/group, group-size, layer, projection, and complete aggregates;
- synthetic, malformed-input, digest, nonfinite, and overflow controls.

## Held

- globally optimal constrained additive fitting;
- complete-model quantization, activations, perplexity, and tasks;
- kernels, timing, hardware, physical, security beyond ingestion, and novelty.

## Exit gate

- source and sample reproduce the frozen spec;
- baseline, projection, and error denominators remain distinct;
- unfavorable residuals remain reported;
- no unresolved critical or major role finding;
- all repository gates pass.
