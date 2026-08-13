# WP-SQ-007: Squareword arithmetic reference

## Objective

Provide a dependency-free Rust reference for independent lane carry and
wrapping complex arithmetic over `SquareWord<N>`.

## In scope

- cell/lane conversion;
- complement, increment, add-with-carry, and two's-complement negation;
- independent X/Y modular addition;
- multiplication by `i` and conjugation;
- direct and Gauss wrapping complex multiply;
- wrapping complex multiply-accumulate, square, and squared norm;
- exhaustive equivalence tests at bounded widths.

## Out of scope

- checked, saturating, widening, fixed-point, or floating arithmetic;
- atomic whole-word execution;
- cost traces, wall-clock benchmarks, ISA, circuits, or hardware;
- any claim that the reference operations are native or faster.

## Exit gate

- all public operations match the admitted specification subset;
- direct and Gauss multiplication agree exhaustively over `SquareWord<3>`;
- carry isolation and full-width carry are tested;
- Rust format, strict lint, tests, and `.roles` validation pass;
- implementation role review has no unresolved critical or major finding.
