# Squaresistor Compact Coupled-Model Reference Wave

Goal: implement the bounded Rust D0 compact-model reference admitted by
WP-SQ-062 and retain only synthetic simulated claims.

| Stage | Status | Result | Next |
|---|---|---|---|
| Device contract dependency | complete | WP-SQ-061 fixed point preserved | keep V1 terminals and controls |
| Owner channels | implemented | continuous alpha-power/subthreshold owner transfer functions | later sourced packet only |
| Operating-point solve | implemented | typed SI units, shared source/body/thermal coupling, explicit nonconvergence | preserve fail-closed packets |
| Transients | implemented | four DC states, all 12 directed transitions, terminal energy, deterministic step history | D1 operator specification |
| Controls | implemented | independent pair, shared-no-cross, scalar collapse, matched separate | preserve baselines |
| Calibration | held | synthetic fixtures only | later sourced or measured coefficients |

The canonical report is emitted by
`cargo run --bin squaresistor_compact_report -- [OUTPUT.txt]`. The default
target is `target/research/squaresistor-compact/synthetic-sweep-report.txt`.

No TCAD, fabrication, retained-memory, operator-circuit, routed-area, CPU, or
silicon-performance claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
