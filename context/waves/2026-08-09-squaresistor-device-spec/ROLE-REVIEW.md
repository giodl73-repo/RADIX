# WP-SQ-061 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/SQUARESISTOR-DEVICE.md`,
`specs/SQUARESISTOR-COMPACT-MODEL.md`, `docs/SQUARESISTOR.md`, and the
WP-SQ-061 wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The electrical contract realizes a product of two binary classifications and does not impose scalar ordering. |
| Information Theory Auditor | pass | Four input/output combinations remain exactly two bits; no capacity gain is claimed. |
| Computer Architecture Realist | pass | The device supplies only a vector switch; higher gates, storage, and CPU operations remain separate circuits. |
| Device Physics Reviewer | pass | Terminals, observables, coupling, variation, thresholds, transitions, and candidate geometry are named and falsifiable. |
| Experimental Methodologist | pass | Two-transistor, scalar dual-gate, multilevel, and ideal controls can remove the proposed advantage. |
| Prior-Art & Novelty Auditor | pass | Dual-gate, ambipolar, nanowire, and multichannel precedents are retained without claiming novelty. |
| Reliability Steward | pass | Per-axis, cross-axis, correlated, transition, and variation failures remain distinct. |
| Algorithm Researcher | defer | No algorithmic result is introduced. |
| ISA & Compiler Designer | defer | No instruction or register contract is introduced. |
| Notation & Semantics Editor | pass | Squaresistor, SquareFET, Squarecell, state, input, current, and retained storage are separated. |
| Citation & Evidence Editor | pass | Precedents support feasibility analogies only and do not establish vector-output independence. |
| Benchmark Numeracy Checker | pass | Direct swing, disturbance, normalized coupling, area, and transition denominators are explicit. |
| Research Integrity & Provenance | pass | The first artifact is labeled hypothesized and cannot be mistaken for simulated or measured evidence. |
| Fault & Security Boundary | defer | Side-channel analysis waits for a circuit or array, but separate currents and correlated leakage are exposed for later review. |
| Hardware Implementer | pass | The spec names what must be contacted, driven, sensed, varied, and compared. |
| Semiconductor Process Integration Reviewer | pass | Shared source/body and stacked channels remain candidates until process sequence, contact pitch, variation, and yield are declared. |
| Analog & Mixed-Signal Designer | pass | Separate sense paths, thresholds, noise margins, loading, and calibration are included in the device cost. |
| VLSI Physical Design Engineer | pass | Contacted footprint, routing tracks, shielding, pin access, and block-level timing remain required before density or speed promotion. |
| Research Panel | pass | This is a bounded device contract, not a premature claim that a Squaresistor has been fabricated. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQDV-001 | critical | Two gates feeding one scalar current could be mislabeled a two-dimensional output. | Closed: separate `DX/IX` and `DY/IY` sense paths are mandatory. |
| SQDV-002 | critical | A drawing of two colocated transistors could hide the full cost of the second device. | Closed: shared and duplicated contacts, routes, selectors, sensing, and area are reported separately against matched transistors. |
| SQDV-003 | major | A transistor could be described as storing a Squarebit without retention physics. | Closed: V1 is volatile; Squarecell storage requires another specification. |
| SQDV-004 | major | Independent axes could be asserted without a measurable disturbance definition. | Closed: direct swings, cross disturbances, normalized `rho`, surfaces, and confusion matrices are required. |
| SQDV-005 | major | Native geometric gates could be inferred from two channels. | Closed: V1 supplies a vector switch only; cross-axis gates remain circuit/device follow-ons. |
| SQDV-006 | major | A favorable active-area sketch could omit routing and sensing. | Closed: contacted footprint, tracks, isolation, calibration, selectors, and sense circuitry are mandatory. |
| SQDV-007 | major | One failed material stack could be generalized to all `B^2` devices. | Closed: falsification is geometry- and operating-envelope-specific. |
| SQDV-008 | minor | `Squaresistor` may imply a wholly new transistor mechanism. | Closed: `SquareFET` is accepted as a descriptive alias and prior device families remain explicit. |
| SQDV-009 | major | Existing roles could review physics while leaving process integration, sensing peripherals, and routed layout without explicit owners. | Closed: dedicated process-integration, analog/mixed-signal, and VLSI physical-design roles are now indexed and required for later waves. |
| SQDV-010 | major | A compact model could be mistaken for SPICE, TCAD, or a calibrated silicon prediction. | Closed: the model wraps declared owner transfer functions, labels synthetic parameters, and limits evidence to the simulated packet. |
| SQDV-011 | major | Nonlinear shared-source or thermal solving could silently accept a nonconverged state. | Closed: iteration limits, residuals, parameter validation, and explicit nonconvergence are normative. |

## Fixed point

WP-SQ-061 is admitted for a bounded WP-SQ-062 Rust compact-model reference.
There are no unresolved critical or major findings. No physical implementation
claim is admitted.
