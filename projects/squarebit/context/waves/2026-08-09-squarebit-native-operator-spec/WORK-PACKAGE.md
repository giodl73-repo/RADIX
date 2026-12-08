# WP-SQ-063: native-operator circuit specification

## Objective

Freeze the vector circuit library, strongest ordinary controls, characterization
vectors, native-operation rule, and operator-level promotion boundary.

## In scope

- componentwise Boolean, per-axis, swap, rotate, controlled-flip, mux, and
  compare circuits;
- complementary vector logic;
- timing, throughput, area, energy, load, route, and disturbance;
- exhaustive truth tables and transition characterization.

## Out of scope

- atomic storage;
- CPU scheduling;
- measured fabrication;
- transistor-count-only speed claims.

## Exit gate

- every operator has a matched control and exact behavior;
- native terminology requires a characterized vector circuit;
- no unresolved critical or major role finding.
