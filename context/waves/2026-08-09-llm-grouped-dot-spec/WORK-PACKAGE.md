# WP-SQ-051: LLM grouped low-bit dot-product specification

## Objective

Freeze exact groupwise factoring, conventional bitplane parity, interaction
semantics, checked arithmetic, and discriminating controls before code.

## In scope

- one nonempty group and one shared signed codebook;
- direct lookup, Squarebit axes, packed bitplanes, and interaction;
- exact dot-product outputs and unweighted operation vectors;
- exhaustive bounded equivalence and failure controls.

## Out of scope

- coefficient fitting, group scales, zero points, or side metadata;
- real tensors, model quality, perplexity, or training;
- SIMD/GPU kernels, timing, energy, hardware, security, or novelty.

## Exit gate

- the packed-bitplane baseline receives the same algebraic optimization;
- data-dependent and fixed work have stable denominators;
- null results cannot be suppressed;
- no unresolved critical or major role finding.
