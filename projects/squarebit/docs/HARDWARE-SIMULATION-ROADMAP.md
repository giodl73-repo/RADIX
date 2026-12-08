# Squaresistor and Native-CPU Simulation Roadmap

## Thesis

Native Squarebit hardware is interesting only if two exposed electrical
dimensions survive device coupling, circuit peripherals, timing closure, and
strong packed/SIMD controls.

The program therefore advances through three independently falsifiable layers.

## Layer D0: coupled device model

Governing artifacts:

- `specs/SQUARESISTOR-DEVICE.md`
- `specs/SQUARESISTOR-COMPACT-MODEL.md`
- WP-SQ-061 / WP-SQ-062

Question:

> Can two gate-controlled, separately sensed channels share physical elements
> while preserving useful margins?

Output:

- current-vector surfaces;
- direct and cross transconductance;
- delay and energy;
- coupling and variation sweeps;
- exact independent-pair and scalar-collapse controls.

Current delivered reference:

- `src/squaresistor_compact.rs` implements the bounded Rust D0 model with
  typed SI-unit packets, one continuous alpha-power/subthreshold owner channel
  per axis, explicit shared-source/body/thermal/static-gate coupling,
  deterministic operating-point/transient solves, a backward-Euler dynamic
  shared-source state, four DC states, all 12 directed transitions, and
  fail-closed invalid-packet/nonconvergence paths.
- `src/bin/squaresistor_compact_report.rs` writes the canonical synthetic
  provenance-bearing text report under `target/research/squaresistor-compact/`
  by default.

Deletion gate:

If no parameter region combines independent classification with meaningful
sharing, stop the stacked twin-channel candidate before circuit promotion.

## Layer D1: native operator circuits

Governing artifact:

- `specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md`
- WP-SQ-063 / WP-SQ-064

Question:

> Which vector Boolean or geometric operations retain an advantage after
> complementary devices, loading, routing, and sensing are included?

Output:

- truth-table-proved vector standard-cell candidates;
- timing arcs, throughput, area, energy, and loading;
- matched two-lane CMOS and packed controls;
- operator Pareto and break-even surfaces.

Current delivered reference:

- `src/squarebit_native_operators.rs` implements the bounded Rust D1
  native-operator reference with exact typed operator semantics, exhaustive
  truth tables and directed input transitions, typed circuit networks,
  characterized effective arcs traced to named WP-SQ-062 packets, matched
  owner baselines plus required negative controls, separate latency and
  throughput reporting, deterministic Pareto classification, and fail-closed
  packet/network/denominator/nonconvergence handling.
- `src/bin/squarebit_native_operators_report.rs` writes the canonical
  synthetic provenance-bearing text report under
  `target/research/squarebit-native-operators/` by default.

Deletion gate:

If vector operators are dominated after contacted layout and route estimates,
do not create a Squarebit ISA performance claim.

## Layer D2: cross-layer CPU projection

Governing artifact:

- `specs/SQUAREBIT-CROSS-LAYER-PERFORMANCE.md`
- WP-SQ-065 / WP-SQ-066

Question:

> Do characterized native operators improve complete workload schedules after
> clock, issue, memory, conversion, synchronization, area, and faults?

Output:

- deterministic scheduled traces;
- cycles, critical path, throughput, memory, energy, and routed-area vectors;
- Amdahl decomposition;
- sensitivity and break-even surfaces;
- retained wins, losses, ties, and algorithmic null results.

Deletion gate:

If gains disappear against packed/SIMD execution or after clock and routing
costs, retain the device/circuit result but stop CPU promotion.

## Dependency graph

```text
WP-SQ-061 device contract
        |
        v
WP-SQ-062 compact model
        |
        v
WP-SQ-063 operator specification
        |
        v
WP-SQ-064 operator reference
        |
        v
WP-SQ-065 cross-layer specification
        |
        v
WP-SQ-066 performance reference
```

TCAD, fabrication, retained Squarecell memory, and measured CPU work are
separate later branches. Simulation cannot promote itself into measurement.
