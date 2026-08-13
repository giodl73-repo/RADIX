# WP-SQ-025: descriptor algebra and precision specification

## Objective

Define programmable descriptor rules and reported-precision semantics while
recording direct tagged-architecture and units-of-measure prior art.

## In scope

- semantic rule key, action, and failure outcomes;
- exact, reported, measured, and unknown precision states;
- significant digits versus resolution versus uncertainty;
- conversion, arithmetic, comparison, and rounding policy boundaries;
- tagged architecture, programmable metadata, capability, and static-unit
  controls;
- bounded next Rust scope.

## Out of scope

- Rust precision implementation;
- uncertainty distributions, coverage, correlation, or propagation;
- general dynamic rule cache or ISA implementation;
- physical, performance, atomicity, reliability, or novelty claims.

## Exit gate

- significant digits cannot masquerade as uncertainty;
- arithmetic never uses an unnamed propagation heuristic;
- rounding is delayed to a declared reporting boundary;
- direct prior art is attached to the claim boundary;
- no unresolved critical or major role finding.
