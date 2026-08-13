# WP-SQ-050: LLM four-state quantization reference

## Objective

Implement the admitted four-entry codebook and matrix-vector bakeoff in Rust.

## Delivered

- unrestricted, axis-additive, axis-interaction, and uniform INT2 codebooks;
- exact checked decomposition and reconstruction;
- lookup, additive, interaction, and packed-INT2 matvec lowerings;
- independent unweighted operation vectors;
- seven focused tests including 256 exhaustive two-by-two matrices.

## Held

- accuracy, perplexity, training, and real-model fitness;
- group scales, zero points, outliers, and side metadata;
- optimized kernels and weighted architecture comparison;
- physical implementation, security, reliability, and novelty.

## Exit gate

- exact compatible outputs and typed incompatibility;
- null/tradeoff result retained;
- no unresolved critical or major role finding;
- all repository gates pass.
