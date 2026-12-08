# WP-SQ-007 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/squareword.rs`, `src/lib.rs`,
`tests/squareword.rs`, `README.md`, and the WP-SQ-007 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | X/Y lanes remain in `B^N`; all arithmetic is explicitly modulo `2^N`; direct and Gauss `CMUL` are exhaustively equivalent over all `SquareWord<3>` operand pairs. |
| Information Theory Auditor | pass | `SquareWord<N>` remains exactly `2N` bits; arithmetic introduces no capacity claim. |
| Computer Architecture Realist | pass | Methods are labeled wrapping reference operations; README and wave deny native instruction or cost meaning. |
| Experimental Methodologist | pass | Familiar examples, exhaustive bounded equivalence, boundary carry, lane isolation, and round trips are deterministic and reproducible. |
| Reliability Steward | pass | Carry out is explicit; wrapping behavior is named; checked, saturating, widening, fixed-point, and fault modes remain out of scope. |
| Algorithm Researcher | defer | WP-SQ-008 will compare direct/Gauss arithmetic and packed/SIMD baselines using the frozen cost vector. |
| ISA & Compiler Designer | pass | Product lanes and wrapping complex mode remain typed at the API boundary; no lowering claim is made. |
| Notation & Semantics Editor | pass | X is real, Y is the imaginary coefficient, cell zero is least significant, and multiply-by-i is `(-Y,X)`. |
| Benchmark Numeracy Checker | defer | WP-SQ-008 owns operation, depth, routing, width, and movement counts; this wave reports correctness only. |
| Research Integrity & Provenance | pass | Implemented behavior is separated from proposed native architecture and measured physics. |
| Library Maintainer | pass | Construction validates lane width; public operations preserve invariants; the crate remains dependency-free and unsafe-free. |
| Device Physics Reviewer | defer | WP-SQ-004 owns physical carry, routing, sensing, and writeback feasibility. |
| Fault & Security Boundary | defer | WP-SQ-003 owns overflow misuse, fault injection, leakage, and coupled-axis failure analysis. |
| Research Panel | pass | The implementation is the smallest executable subset needed to test admitted word semantics without promoting performance. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQW-001 | major | General `CMUL` could silently imply exact signed arithmetic despite finite lanes. | Closed: the API and wave implement only explicitly named wrapping arithmetic. |
| SQW-002 | major | A compact `CMUL` name could be mistaken for a native or atomic instruction. | Closed: method, documentation, and wave separate mathematical result, native cost, and atomic publication. |
| SQW-003 | minor | Internal cell reconstruction used an infallible `expect` through a fallible public constructor. | Closed: a crate-private validated-value constructor preserves the proven invariant without a false panic surface. |

## Fixed point

WP-SQ-007 is admitted. There are no unresolved critical or major findings.
Deferred benchmark, physical, and assurance claims are owned by WP-SQ-008,
WP-SQ-004, and WP-SQ-003 respectively.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (15 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
