# WP-SQ-064: Squarebit native-operator circuit reference

## Objective

Implement the first executable Rust D1 reference for native Squarebit operator
circuits, consuming named WP-SQ-062 packets and reporting matched operator
truth tables, timing, throughput, area, energy, routing, and negative
controls without promoting any CPU claim.

## In scope

- exact typed semantics for `BUF.XY`, `NOT.XY`, `AND.XY`, `OR.XY`, `XOR.XY`,
  `FLIP.X`, `FLIP.Y`, `SWAP`, `ROT.R`, `ROT.L`, `CFLIP.X<-Y`, `CFLIP.Y<-X`,
  `MUX.XY`, and `CMP.XY`;
- exhaustive truth tables and all directed input transitions whose declared
  outputs change;
- typed circuit networks of instances, pins, nets, classifiers, routes, and
  named shared elements;
- characterized effective arcs traced to named WP-SQ-062 packets plus declared
  synthetic circuit coefficients;
- matched ordinary separate, packed, and factored controls plus native vector,
  ideal zero-coupling vector, and required negative controls;
- separate latency, throughput, area, energy, load, drive, route, disturbance,
  and temporary-invalid-vector evidence;
- deterministic Pareto classification and break-even sweeps across coupling,
  load, route, and drive;
- canonical provenance-bearing text report CLI and focused tests.

## Out of scope

- transistor-level SPICE, TCAD, foundry characterization, Liberty export, or
  layout signoff;
- retained storage, atomicity, arrays, workloads, schedulers, or CPU speed
  projections;
- fabricated silicon numbers, process claims, or measured standard-cell data;
- any scalar winner score collapsing latency, throughput, area, and energy.

## FACES checkpoints

- **Frame:** owner system and falsification rules are explicit.
- **Audit:** WP-SQ-062, WP-SQ-063, docs, and existing cost/Pareto conventions
  are source-backed.
- **Compare:** internal analogue reuse/adapt/avoid and bounded external
  semantic comparators are recorded in the wave README.
- **Evaluate:** no unresolved critical or major role finding.
- **Slice:** one synthetic packet, one complete report CLI, and focused tests
  provide the vertical proof surface.

## Exit gate

- every required operator matches the exhaustive truth table;
- every retained timing arc traces to a named compact packet or declared
  synthetic coefficient;
- strongest ordinary controls and required negative controls remain present;
- native admission rejects unpacked or scalar-collapsed impostors;
- no unresolved critical or major role finding;
- all repository validation gates pass.
