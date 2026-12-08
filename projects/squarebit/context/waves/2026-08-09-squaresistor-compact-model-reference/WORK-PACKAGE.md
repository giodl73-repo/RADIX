# WP-SQ-062: Squaresistor compact coupled-model reference

## Objective

Implement the first executable Rust compact model for the V1 Squaresistor
contract using typed SI-unit parameters, ordinary owner channels, explicit
coupling, deterministic operating-point/transient solves, matched controls,
and a provenance-bearing text report.

## In scope

- one continuous alpha-power/subthreshold owner transfer function per axis;
- typed SI-unit packets for channels, coupling, loads, timing, and solver
  settings;
- shared-source, body, static gate, thermal, and capacitance-matrix coupling;
- explicit nonlinear operating-point iteration with fail-closed
  nonconvergence;
- four DC states, all 12 directed nonidentity transitions, fixed-threshold
  classification, direct/cross swings, `rho`, terminal energy, and solver
  diagnostics;
- exact independent-pair, shared-no-cross, scalar-collapse, and matched
  separate-transistor controls;
- deterministic synthetic packets clearly labeled synthetic and a canonical
  text report/CLI;
- focused unit and integration tests for symmetry, parity, monotonic coupling,
  invalid packets, scalar collapse, finite outputs, deterministic
  serialization, and explicit nonconvergence.

## Out of scope

- SPICE, TCAD, transport equations, fabrication, or calibrated silicon claims;
- native Squarebit operator circuits, standard cells, timing closure, or
  routed layout;
- retained Squarecell memory, arrays, ECC, or CPU performance projection;
- Monte Carlo distributions, sourced runtime coefficients, novelty, or
  security claims beyond fail-closed parameter handling and explicit
  diagnostics.

## Exit gate

- zero coupling reproduces the matched separate-owner pair;
- shared-no-cross, scalar-collapse, and matched separate controls remain
  explicit in code and report;
- all four states and 12 directed transitions are retained with deterministic
  serialization;
- invalid packets and nonconvergence fail explicitly;
- no unresolved critical or major role finding;
- all repository validation gates pass.
