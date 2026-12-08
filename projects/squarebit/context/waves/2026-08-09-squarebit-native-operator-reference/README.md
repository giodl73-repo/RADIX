# Squarebit Native Operator Reference Wave

Goal: implement the bounded Rust D1 native-operator circuit reference admitted
by WP-SQ-064 while keeping conventional complementary logic and matched
ordinary controls authoritative.

## FRAME

- owner system: conventional complementary logic, strongest factored ordinary
  CMOS, and matched two-lane controls remain authoritative;
- missing capability: a deterministic characterized vector-cell network and
  report consuming WP-SQ-062 packets;
- thesis: some `B^2` operators may improve lane throughput or cost vectors, but
  none is presumed faster and CPU promotion is deleted if matched controls
  dominate;
- non-goals: transistor-level SPICE, TCAD, contacted-layout signoff, CPU
  scheduling, atomic storage, or measured silicon;
- falsification: any truth-table mismatch, hidden unpacking outside the
  declared cell, missing peripherals/routes, missing compact-traceability, or
  domination after matched cost accounting.

## AUDIT

Read and traced:

- `CONTEXT.md`, `AGENTS.md`, `README.md`;
- `specs/SQUARESISTOR-DEVICE.md`,
  `specs/SQUARESISTOR-COMPACT-MODEL.md`,
  `specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md`;
- `docs/HARDWARE-SIMULATION-ROADMAP.md`;
- `src/squaresistor_compact.rs`, `tests/squaresistor_compact.rs`;
- the WP-SQ-063 admitted spec wave.

What changed from the audit:

- WP-SQ-062 already supplies the typed SI-unit, fail-closed, deterministic
  compact-sweep substrate needed for D1 arc provenance;
- D1 must keep route, sense, select, and packing costs explicit instead of
  assuming device sharing implies a win;
- latency and throughput must remain separate and no scalar winner score is
  admissible.

## COMPARE

### Internal analogues

| Artifact | Classification | Reason |
|---|---|---|
| `src/squaresistor_compact.rs` | reuse | typed units, deterministic serialization, named controls, and fail-closed sweep diagnostics map directly to D1. |
| `src/view_corpus.rs` | reuse | deterministic Pareto frontier handling with no weighted automatic winner matches the D1 comparison contract. |
| `src/feature_switching.rs` | adapt | ordered break-even accounting informs per-dimension sweep ledgers, but D1 needs SI-unit timing/energy rather than abstract losses. |
| `src/algorithms.rs` | adapt | explicit cost vectors and matched owner baselines are useful, but abstract operation counts are not physical timing or energy evidence. |

### External semantic comparators

- Liberty-style timing arcs/effective capacitance: adapted only at the level
  of named pin-to-pin arcs and load-aware timing surfaces; this wave does not
  emit a Liberty file or claim foundry characterization.
- Standard-cell matched characterization: adapted as equalized drive/load/slew
  comparisons across vector and ordinary candidates; this wave does not claim a
  routed standard-cell library.
- Logical-effort-style delay decomposition: adapted only as a bounded split
  between compact-device delay and explicit route/classifier terms; this wave
  does not claim a process-independent delay law.

## EVALUATE

Role review closed the critical and major implementation findings for hardware,
analog, process, architecture, method, and simplicity lenses. See
[ROLE-REVIEW.md](ROLE-REVIEW.md).

## SLICE

Implemented:

- `src/squarebit_native_operators.rs`;
- `src/bin/squarebit_native_operators_report.rs`;
- `tests/squarebit_native_operators.rs`.

The canonical report is emitted by
`cargo run --bin squarebit_native_operators_report -- [OUTPUT.txt]`. The
default target is
`target/research/squarebit-native-operators/synthetic-operator-report.txt`.

Deletion gate: if the native vector candidates remain dominated after matched
controls and the retained sweeps, stop before WP-SQ-065/066 CPU promotion.
