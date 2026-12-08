# WP-SQ-049: LLM four-state quantization specification

## Objective

Define the first capacity-matched Squarebit bakeoff for four-entry weight
codebooks and checked matrix-vector lowering.

## In scope

- distinguish four-state/two-bit from conventional 4-bit quantization;
- unrestricted, axis-additive, axis-interaction, and uniform INT2 codebooks;
- exact separability test and deterministic lowering equivalence;
- unweighted decode and accumulation traces;
- explicit K/V capacity and layout negative controls.

## Out of scope

- implementation in this wave;
- real model tensors, training, perplexity, or downstream quality;
- group quantization metadata, optimized kernels, measured performance;
- hardware realization, energy, reliability, security, or novelty.

## Exit gate

- capacity and codebook semantics are exact;
- packed INT2 and unrestricted LUT controls are not weakened;
- a nonseparable negative fixture is mandatory;
- no unresolved critical or major role finding.
