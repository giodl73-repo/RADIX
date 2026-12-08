# WP-SQ-029 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/STATE-LOWERING-BAKEOFF.md`,
`specs/STATE-MATRICES.md`, `docs/ALGORITHM-ROADMAP.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Both kernels have exact Boolean equations, named dimensions, and synchronous semantics independent of storage. |
| Information Theory Auditor | pass | Every lowering represents the same `I * D` logical bits; sparsity and packing do not change information content. |
| Computer Architecture Realist | pass | Packed rows and bit planes are both strong controls; setup conversion is excluded but disclosed, and no device inference is allowed. |
| Device Physics Reviewer | defer | Representation events cannot supply cell, array, peripheral, sensing, or routing weights. |
| Experimental Methodologist | pass | Opposing row/plane workloads, complete small spaces, exact-output agreement, and retained nulls form a discriminating first bakeoff. |
| Prior-Art & Novelty Auditor | pass | All four layouts and both workload families are treated as established controls, not Squarebit inventions. |
| Reliability Steward | pass | Graph invariants and unsupported shapes fail explicitly; canonical output equality detects lowering divergence. |
| Algorithm Researcher | pass | Frontier propagation and guarded workflow claim exercise materially different access orientations. |
| ISA & Compiler Designer | pass | Representation events are not equated with instructions; future lowering and vectorization remain compiler/ISA questions. |
| Notation & Semantics Editor | pass | Graph and workflow dimension meanings are fixed locally; relation direction remains `[source][destination]`. |
| Benchmark Numeracy Checker | pass | Setup, kernel, conversion, relation work, storage events, and advanced counts have explicit denominators and exclusions. |
| Research Integrity & Provenance | pass | Expected strengths are hypotheses, and familiar layouts are named as controls. |
| Fault & Security Boundary | defer | Timing leakage, concurrent mutation, and malformed external persistence are outside this deterministic kernel wave. |
| Library Maintainer | pass | WP-SQ-030 can be isolated in one module without altering the existing `StateMatrix` contract. |
| Research Panel | pass | The design can produce useful ties and tradeoffs without requiring a universal winner. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SLB-001 | major | Converting every input to the favored layout inside the measured region could manufacture or erase a win. | Closed: setup and canonical output conversion are excluded and disclosed for every path. |
| SLB-002 | major | Giving bit planes packed adjacency while other layouts scan scalar edges would confound state and topology. | Closed: every first-wave graph path scans the same dense `I * I` relation. |
| SLB-003 | major | One workload could predetermine a preferred layout. | Closed: graph plane propagation and workflow row transitions pull in opposing directions. |
| SLB-004 | major | Representation events could be presented as CPU instructions or time. | Closed: counts are unweighted semantic events; runtime and ISA claims remain held. |
| SLB-005 | major | Sparse storage could be compared only on favorable low-density fixtures. | Closed: bounded exhaustion includes every valid density; results retain density context. |
| SLB-006 | minor | Short-circuit evaluation could make counts dependent on incidental loop order. | Closed: dense relation scans examine all edges and each kernel declares its evaluated masks/predicates. |

## Fixed point

WP-SQ-029 is admitted. There are no unresolved critical or major findings.
WP-SQ-030 may implement the four Rust paths and bounded exhaustive fixtures.
Runtime, ISA, adjacency-layout, concurrency, physical, reduced-defect, and
novelty claims remain held.
