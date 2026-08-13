# WP-SQ-030 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/state_bakeoff.rs`, `tests/state_bakeoff.rs`,
`specs/STATE-LOWERING-BAKEOFF.md`, and the WP-SQ-030 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Four independent stores implement the same frozen Boolean equations and return one canonical state type. |
| Information Theory Auditor | pass | Every backend begins and ends with the same logical bits; packing and sparsity remain representation choices. |
| Computer Architecture Realist | pass | Setup/result conversions are marked excluded, graph topology is held constant, and representation events are not called instructions or performance. |
| Device Physics Reviewer | defer | No event weight, circuit, array, peripheral, or physical state realization is supplied. |
| Experimental Methodologist | pass | Graph and workflow spaces are complete at two items, transparent oracles are independent, and opposing access fixtures are retained. |
| Prior-Art & Novelty Auditor | pass | Packed, bit-sliced, scalar, sparse, graph, and workflow methods remain established controls with no novelty claim. |
| Reliability Steward | pass | Invalid graph invariants and bit-plane bounds return typed failures; exact canonical equality catches backend corruption. |
| Algorithm Researcher | pass | The graph fixture favors population planes while a one-item selection reduces packed-row access, establishing a useful tradeoff rather than a forced winner. |
| ISA & Compiler Designer | defer | Logical representation events require generated-code and target-specific analysis before instruction conclusions. |
| Notation & Semantics Editor | pass | Dimension meanings, dense relation direction, exclusions, and event types remain explicit. |
| Benchmark Numeracy Checker | pass | All graph paths examine `I * I` edges; snapshot bits and storage-specific fields use consistent denominators and zero unrelated fields. |
| Research Integrity & Provenance | pass | The null universal-winner result and excluded conversion costs are retained rather than hidden. |
| Fault & Security Boundary | defer | Concurrent access, timing leakage, malformed persistence, and injected faults remain outside deterministic kernels. |
| Library Maintainer | pass | The new module is dependency-free safe Rust, bounded at the bit-plane boundary, and leaves existing state/numeric APIs unchanged. |
| Research Panel | pass | WP-SQ-030 supplies a credible first state-layout bakeoff and correctly stops at unweighted architectural semantics. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SLR-001 | major | A shared canonical kernel behind four adapters would not be an independent lowering comparison. | Closed: each store executes its own graph and workflow kernel; canonical conversion occurs only before/after the excluded boundary. |
| SLR-002 | major | Boolean short-circuiting could make declared reads and edge examinations differ from executed accesses. | Closed: operands and every dense relation edge are explicitly loaded before predicate combination. |
| SLR-003 | major | Bit shifts at item 128 or above would be invalid for a `u128` plane. | Closed: the bit-plane path rejects more than 128 items before conversion or kernel execution. |
| SLR-004 | major | An aggregate winner could be inferred by comparing unlike event fields. | Closed: there is no weighted score; the retained result is an access-vector tradeoff. |
| SLR-005 | major | Graph frontier could violate its declared subset-of-visited invariant. | Closed: every path shares explicit pre-kernel validation and exhaustive valid-state coverage. |
| SLR-006 | minor | Storage-specific accounting could leak events from adapter code or another layout. | Closed: conversions are excluded and tests require unrelated event fields to remain zero. |

## Fixed point

WP-SQ-030 is admitted. There are no unresolved critical or major findings.
A next wave may test packed versus sparse adjacency, density sweeps, complete
workflow lifecycles, and larger deterministic fixtures. Runtime, generated
instructions, concurrency, physical performance, reduced-defect, atomicity,
and novelty claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (97 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
