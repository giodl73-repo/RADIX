# WP-SQ-024 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/tagged_quantity.rs`, `tests/tagged_quantity.rs`,
`specs/TAGGED-QUANTITIES.md`, `docs/TAGGED-QUANTITIES.md`, README and roadmap
updates, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Exact linear and affine conversions, quantity-kind rules, point/interval arithmetic, and checked failure semantics match the frozen bounded registry. |
| Information Theory Auditor | pass | `SquareWord<32>` carries exactly 32 value bits and 32 descriptor bits; registry semantics are external context, not extra in-word capacity. |
| Computer Architecture Realist | pass | The reference has no atomic-word, native-lookup, latency, area, or energy claim; an ordinary packed 64-bit value/tag is the direct control. |
| Device Physics Reviewer | defer | Physical coherence of the complete X/Y lanes and descriptor lookup remains unmodeled. |
| Experimental Methodologist | pass | Signed edge cases, 20,001 metre round trips, affine temperature cases, incompatibilities, source policies, overflow, unknown IDs, and version mismatch are deterministic. |
| Prior-Art & Novelty Auditor | defer | A dedicated wave must compare tagged architectures, units libraries, tagged memory, capabilities, and provenance systems before novelty discussion. |
| Reliability Steward | pass | Unknown descriptors, registry mismatches, inexact conversions, overflow, incompatible dimensions/kinds, and source-policy violations fail closed. |
| Algorithm Researcher | pass | Lookup-selected conversion plus checked arithmetic demonstrates behavior beyond decorative representation. |
| ISA & Compiler Designer | pass | The descriptor regularizes dynamic semantics, while static units types and ordinary packed tags remain required controls. |
| Notation & Semantics Editor | pass | X payload, Y identifier, descriptor, quantity kind, dimension, unit, source, point, and interval remain distinct. |
| Benchmark Numeracy Checker | defer | Registry lookup, conversion arithmetic, descriptor storage, and synchronization require a separate complete cost trace. |
| Research Integrity & Provenance | pass | Current BIPM/NIST sources anchor SI claims; bounded source derivation is not presented as general provenance or uncertainty handling. |
| Fault & Security Boundary | pass | Unknown and version-mismatched tags fail before operation; preserve policies return an explicit discarded-source record. |
| Library Maintainer | pass | Registry semantics are isolated from `SquareWord`; public types and typed errors bound future extension. |
| Research Panel | pass | The reference validates Y as operational meaning while preserving honest capacity, atomicity, and prior-art boundaries. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| TQR-001 | major | Converting the right operand to the left unit could force avoidable rounding. | Closed: compatible linear arithmetic selects the registry's exact finest canonical unit; `2 m + 50 cm = 2500 mm`. |
| TQR-002 | major | Celsius point offsets could be applied to intervals. | Closed: point and interval units have separate kinds and transforms; interval conversion has zero offset. |
| TQR-003 | major | A raw Y identifier could silently change meaning across registry versions. | Closed: persistence uses an envelope binding registry ID and semantic version; mismatch fails closed. |
| TQR-004 | major | Mixed-source arithmetic could erase provenance silently. | Closed: require, preserve-left/right, and derive policies return an auditable merge record. |
| TQR-005 | major | Co-resident lanes could imply atomic 64-bit updates. | Closed: the reference supplies no atomic API and documentation retains the ordinary atomic packed-word baseline. |
| TQR-006 | minor | The bounded `DerivedAB` source could be mistaken for a general lineage graph. | Closed: scope names exactly two sources and holds general provenance allocation. |

## Fixed point

WP-SQ-024 is admitted. There are no unresolved critical or major findings.
The result establishes operational type/unit/source semantics over X/Y lanes.
Prior art, multiplication/division, uncertainty, general lineage, atomicity,
physical realization, and performance claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (81 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
