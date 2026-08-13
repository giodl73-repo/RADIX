# WP-SQ-024: tagged quantity reference

## Objective

Implement the bounded exact registry from WP-SQ-023 and verify numeric,
semantic, provenance, persistence, and Squareword round-trip behavior.

## In scope

- signed 32-bit X payload and 32-bit Y descriptor identifier;
- immutable versioned descriptors for three length units, temperature points,
  temperature intervals, two sources, and derived A+B provenance;
- exact affine conversion and checked add/subtract;
- dimension, kind, source, overflow, rounding, and registry failures;
- registry-bound persistence envelope and SquareWord round trips.

## Out of scope

- multiplication, division, comparison, uncertainty, or quality propagation;
- complete SI/non-SI registry or general provenance graph;
- atomic Squareword implementation;
- performance, physical, reliability, metrological, or novelty claims.

## Exit gate

- signed payload and descriptor bits round-trip exactly;
- length and temperature conversions respect scale, offset, and interval rules;
- incompatible dimensions and forbidden point operations fail closed;
- source loss or derivation is explicit;
- registry mismatch, rounding, and overflow fail deterministically;
- strict Rust, repository, and role gates pass.
