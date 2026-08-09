# WP-SQ-001: Foundational reference model

## Objective

Provide a dependency-free executable model of `B^n` sufficient to test the
frozen algebra and Squarebit geometric gates.

## In scope

- immutable validated `DimBit` values;
- const-generic dimensionality encoded in the Rust type;
- integer conversion with declared coordinate order;
- componentwise AND, OR, XOR, and complement;
- per-axis flip, permutation, swap, controlled flip;
- Squarebit quarter-turns;
- Hamming distance and reflected Gray cycle;
- exhaustive finite property tests through bounded dimensions.

## Out of scope

- claims of hardware advantage;
- `Z_4`, `GF(4)`, quantum, analog, or evidence-logic implementations;
- performance benchmarks presented as device results;
- compiler, ISA, circuit, HDL, or fabrication implementation.

## Exit gate

- `.roles` structure validates;
- formal-algebra, information-theory, architecture, methodology, notation,
  provenance, and maintainer reviews have no unresolved critical or major finding;
- unit tests and `git diff --check` pass;
- wave record contains the review disposition.
