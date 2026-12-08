# WP-SQ-064 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/squarebit_native_operators.rs`,
`src/bin/squarebit_native_operators_report.rs`,
`tests/squarebit_native_operators.rs`, `README.md`, `CONTEXT.md`,
`AGENTS.md`, `docs/HARDWARE-SIMULATION-ROADMAP.md`, and the
WP-SQ-064 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Hardware Implementer | pass | Device instances, ports, nets, routes, classifiers, and matched negative controls are explicit instead of hidden outside the cell. |
| Analog & Mixed-Signal Designer | pass | Vector and scalar sensing costs, temporary invalid vectors, cross disturbance, and scalar-collapse rejection remain visible in the report and tests. |
| Semiconductor Process Integration Reviewer | pass | Shared source/body/thermal and route terms remain synthetic coefficients tied to named compact packets, not process claims. |
| VLSI Physical Design Engineer | pass | Route length, crossings, buffers, load, drive, and a routing-dominated `SWAP` control are charged explicitly. |
| Computer Architecture Realist | pass | Native admission rejects unpacking outside the cell and preserves separate latency versus throughput with strong ordinary baselines retained. |
| Experimental Methodologist | pass | Exhaustive truth tables, full directed transition ledgers, strong owner controls, and negative controls remain executable and deterministic. |
| Library Maintainer | pass | Public APIs stay typed, fail closed, deterministic, and modular; invalid packets, invalid networks, denominator collapse, and compact-model nonconvergence are tested. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQNR-001 | critical | A native candidate could be admitted even after collapsing the vector result into one scalar observation. | Closed: `NegativeScalarDualGate` uses a scalar-collapse observation path, `supports_declared_contract=false`, and native admission rejects it with regression coverage. |
| SQNR-002 | major | `SWAP` could look free if routing and buffering stayed implicit. | Closed: typed route segments, route-area estimates, and a routing-dominated `SWAP` negative control are retained in code, report, and tests. |
| SQNR-003 | major | Vector throughput could be confused with lower latency. | Closed: latency, clock period, issue interval, and throughput per cycle are separate fields, and a throughput-win/clock-regression control is tested. |
| SQNR-004 | major | Ordinary controls could be weakened to naive duplicated lanes. | Closed: separate-lane, packed, and factored ordinary controls are all emitted and kept as the authoritative baselines. |
| SQNR-005 | major | Effective timing arcs could lose traceability back to the compact packet. | Closed: every retained transition carries compact profile, control, source transition, and scenario-factor provenance. |
| SQNR-006 | major | Zero device coupling could hide real routed cross-disturbance. | Closed: a zero-device-coupling but route-coupled negative control remains explicit and is compared against the ideal zero-coupling vector candidate. |
| SQNR-007 | major | Native vector circuits could appear complete without counting required complementary support or proving the declared contract from the typed network itself. | Closed: vector support transistors are charged explicitly and observed outputs are simulated from the emitted ports/nets/classifiers instead of an oracle copy of the truth table. |
| SQNR-008 | major | Packet provenance could drift if reports omitted coefficients, exact packet identity, or escaping. | Closed: canonical text now serializes the full synthetic coefficient surface, escapes header values, and retains an exact-bit compact-packet digest. |
| SQNR-009 | major | Vector output nets and report loads could silently drop the paired axis under asymmetric loading. | Closed: typed nets retain both vector output loads via `paired_load_capacitance`, serialization exposes them, and asymmetric-load regression coverage was added. |
| SQNR-010 | major | Sweep and break-even summaries could report the wrong edge of a passing region or ignore load-sensitive delay and energy. | Closed: break-even selection is sweep-direction aware, delay responds to output load, ordinary candidates charge switched output-load energy, and the strongest ordinary baseline remains explicit. |
| SQNR-011 | major | Compact timing provenance could use the wrong arc owner for unary/remapped operators or hide changed-axis/select-path distinctions. | Closed: D1 traces changed input arcs, suppresses unchanged output-axis delays, and gives `MUX.XY` select-only transitions dedicated synthetic select-path delay and energy terms. |
| SQNR-012 | major | Compact misclassification and control handling could admit non-native or non-conforming comparisons. | Closed: misclassified compact packets fail closed, non-coupled vector controls are rejected from native admission, contract-preserving matched controls remain in Pareto/break-even comparisons, and scalar-collapsed impostors stay excluded from frontier membership. |
| SQNR-013 | major | Output-load energy for remapped vector operators could be charged to the source axes instead of the switched output axes. | Closed: ordinary load energy now keys off output-axis changes, with asymmetric-load `SWAP` regression coverage. |
| SQNR-014 | major | Scalar-collapse negative controls could report vector output loads even though the emitted network exposes only a scalar output. | Closed: scalar-collapse summaries now publish scalar output load only, consistent with the network, delay, and energy paths, with regression coverage. |

## Fixed point

WP-SQ-064 is admitted as a bounded synthetic simulated D1 operator reference.
There are no unresolved critical or major findings. Layout signoff, Liberty
export, retained storage, and WP-SQ-065/066 CPU projection remain future work.

## Validation record

```text
cargo fmt --check                                   pass
cargo clippy --all-targets --all-features -- -D warnings
                                                   pass
cargo test --test squarebit_native_operators --quiet
                                                   pass (28 tests)
cargo test --all-targets                            pass (266 tests across 32 targets)
python C:\src\tracker\repos\standards-protocols\roles\tools\check_roles.py .
                                                   pass
git diff --check                                    pass
cargo run --bin squaresistor_compact_report -- target\research\squaresistor-compact\synthetic-reference-report.txt
                                                   pass
cargo run --bin squarebit_native_operators_report -- target\research\squarebit-native-operators\synthetic-operator-report.txt
                                                   pass
scoped Codex review                                 pass (final commit-scoped helper rerun reported no accepted/actionable findings)
```
