# WP-SQ-023 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/TAGGED-QUANTITIES.md`,
`docs/TAGGED-QUANTITIES.md`, the BIPM SI Brochure 9th edition version 4.01,
NIST conversion guidance, `docs/SQUAREWORDS.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Addition, subtraction, comparison, multiplication, division, affine points, and intervals have distinct compatibility rules. |
| Information Theory Auditor | pass | An N-cell word remains N value bits plus N descriptor bits; registry indirection does not add in-word information. |
| Computer Architecture Realist | pass | Descriptor lookup, conversion arithmetic, registry access, and whole-word synchronization remain charged against packed tagged controls. |
| Device Physics Reviewer | defer | No physical mechanism for a coherent 2N-bit value/descriptor word or native lookup is established. |
| Experimental Methodologist | pass | A bounded registry, exact conversions, adversarial incompatibilities, and strongest conventional baselines are preregistered. |
| Prior-Art & Novelty Auditor | defer | Tagged architectures, units-of-measure types, tagged memory, NaN boxing, capabilities, and provenance systems require a dedicated prior-art wave. |
| Reliability Steward | pass | Unknown, revoked, version-mismatched, overflowed, rounded, or source-incompatible operations fail under explicit policy. |
| Algorithm Researcher | pass | Conversion dispatch and dimension-aware arithmetic offer concrete workloads beyond pure representation. |
| ISA & Compiler Designer | pass | A descriptor key can regularize dynamic dispatch, but static units-of-measure typing and ordinary tagged structs remain controls. |
| Notation & Semantics Editor | pass | Type, quantity kind, dimension, unit, source, quality, and descriptor ID are explicitly non-synonymous. |
| Benchmark Numeracy Checker | pass | Lookup, registry storage, arithmetic, rounding, movement, and synchronization remain separate cost columns. |
| Research Integrity & Provenance | pass | Official current SI material anchors the dimension model; no metrological or novelty claim exceeds the sources. |
| Fault & Security Boundary | pass | Untrusted descriptor IDs fail closed; registry identity/version and derived-provenance growth are explicit attack surfaces. |
| Library Maintainer | pass | The bounded first API can isolate registry semantics from raw SquareWord representation and grow by reviewed descriptors. |
| Research Panel | pass | The mode turns the second lane into operational meaning while preserving the project's state/layout/algebra and claim boundaries. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| TQS-001 | major | One Y bit could be mistaken for a complete physical type system. | Closed: the initial mode uses the entire Y lane as a descriptor ID into a versioned registry. |
| TQS-002 | major | Equal SI dimensions could be treated as sufficient for every operation. | Closed: quantity kind, point/interval role, and operation-specific compatibility are also required. |
| TQS-003 | major | Lookup could be described as performing arbitrary conversion for free. | Closed: lookup selects a checked transform; arithmetic, rounding, range, and table size remain charged. |
| TQS-004 | major | Source could be conflated with unit or assumed statistically independent. | Closed: provenance policy and uncertainty/correlation are separate from conversion. |
| TQS-005 | major | Per-cell atomicity could be promoted to atomic value/descriptor words. | Closed: whole-word atomicity requires a new contract and packed 2N-bit control. |
| TQS-006 | minor | Descriptor IDs could change meaning across registry versions. | Closed: registry identity, version, or content hash is part of persisted semantics. |

## Fixed point

WP-SQ-023 is admitted. There are no unresolved critical or major findings.
Rust implementation is held for WP-SQ-024. Prior art, complete registries,
uncertainty, whole-word atomicity, physical, and performance claims remain
deferred.
