# WP-SQ-052: LLM grouped low-bit dot-product reference

## Objective

Implement checked direct and factored group dot products and retain the
equal-strength packed-bitplane result.

## Delivered

- direct four-entry lookup dot product;
- Squarebit additive and interaction group factoring;
- conventional packed two-bit bitplane factoring;
- distinct access, selection, sum, multiplication, and result-addition counts;
- exhaustive 256-vector equivalence plus density, invalid-input, and overflow
  controls.

## Held

- codebook fitting, scales, zero points, and external tensors;
- perplexity, downstream quality, optimized kernels, or timing;
- hardware area, energy, sensing, reliability, security, or novelty.

## Exit gate

- all compatible paths agree exactly;
- bitplane arithmetic parity is preserved as a null result;
- no unresolved critical or major role finding;
- all repository gates pass.
