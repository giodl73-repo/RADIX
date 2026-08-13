# WP-SQ-063 Role Review

Date: 2026-08-09

Artifact reviewed: `specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Every circuit maps to one frozen Squarebit operation and exact truth table. |
| Information Theory Auditor | pass | Two vector outputs remain two bits; throughput is not capacity. |
| Computer Architecture Realist | pass | Native requires a direct vector circuit and complete cost packet, not notation. |
| Device Physics Reviewer | pass | Circuit parameters must trace to one characterized device packet. |
| Experimental Methodologist | pass | Factored CMOS, packed, ideal, and negative controls can remove apparent wins. |
| Reliability Steward | pass | Temporary invalid vectors and simultaneous-switching disturbance are retained. |
| Benchmark Numeracy Checker | pass | Latency, throughput, area, and energy ratios remain separate. |
| Hardware Implementer | pass | Complementary devices, loads, fanout, pins, and transitions are explicit. |
| Semiconductor Process Integration Reviewer | pass | Contact and route assumptions remain part of the circuit packet. |
| Analog & Mixed-Signal Designer | pass | Loading, thresholds, slew, sense behavior, and scalar collapse are visible. |
| VLSI Physical Design Engineer | pass | Routed swap cost, pin order, buffering, and clock impact are mandatory. |
| Research Panel | pass | The circuit layer cannot skip directly from a device sketch to CPU speedup. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQOP-001 | critical | One n-type vector device could be treated as a complete Boolean family. | Closed: complementary pull-up/pull-down behavior and complete circuits are required. |
| SQOP-002 | critical | Two simultaneous lane results could be reported as half latency. | Closed: latency and throughput are separate outputs. |
| SQOP-003 | major | `SWAP` could be declared free because it is a permutation. | Closed: route length, crossings, capacitance, buffering, and pin order are charged. |
| SQOP-004 | major | Ordinary controls could be two naive duplicated gates. | Closed: strongest shared/factored standard-cell controls are mandatory. |
| SQOP-005 | major | Native could mean only that the ISA names an emulation. | Closed: native requires a characterized direct vector circuit packet. |
| SQOP-006 | major | Device area could omit complementary devices and output loading. | Closed: contacted circuit area, loads, and routing remain in the vector. |

## Fixed point

WP-SQ-063 is admitted for WP-SQ-064 after WP-SQ-062 produces a valid compact
device packet. There are no unresolved critical or major findings.
