# WP-SQ-018 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/GF4-ELIMINATION.md`, `specs/GF4.md`,
`specs/GF4-LOWERING.md`, `specs/COST-MODEL.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Deterministic RREF uses valid field row operations; the nonzero inverse shear agrees with all three nonzero GF(4) elements. |
| Information Theory Auditor | pass | Every backend represents the same four-symbol domain; raw `u8` invalid states are an API issue rather than added information. |
| Computer Architecture Realist | pass | Semantic simplicity, software typing, coefficient gates, and physical implementation remain separate claim layers. |
| Device Physics Reviewer | defer | A one-XOR abstract inverse does not establish a one-gate physical cell transition or reliable native operation. |
| Experimental Methodologist | pass | Canonical pivots, complete-row operations, exact invariants, exhaustive 2x3 coverage, and adversarial fixtures are preregistered. |
| Prior-Art & Novelty Auditor | pass | Gaussian elimination, RREF, GF(4), lookup arithmetic, and coefficient formulas are treated as established. |
| Reliability Steward | defer | Software invalid states are not equated with physical faults; injected gate, memory, and cell faults require a later protocol. |
| Algorithm Researcher | pass | The experiment exercises inversion, multiplication, addition, branching, and row movement in a recognizable hallmark kernel. |
| ISA & Compiler Designer | pass | The typed backend improves semantic selection, while a conventional packed newtype is retained as the proper safety control. |
| Notation & Semantics Editor | pass | Matrix coordinates, field coefficients, packed values, pivots, and rank are distinct and normative. |
| Benchmark Numeracy Checker | pass | Core traces are input-dependent and observed from execution; comparison-only normalization is excluded and cannot support performance claims. |
| Research Integrity & Provenance | pass | The wave explicitly rejects subjective readability and development anecdotes as defect-rate evidence. |
| Fault & Security Boundary | pass | Invalid packed bytes fail before indexing tables; later concrete table timing remains separately reviewable. |
| Library Maintainer | pass | Canonical output and typed errors provide a stable API target without weakening existing scalar or matrix invariants. |
| Research Panel | pass | This is a disciplined test of whether the algebra simplifies reasoning, with an honest boundary around “less buggy.” |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFE-001 | major | Raw `u8` could make the packed baseline artificially unsafe. | Closed: the spec requires validation and acknowledges an ordinary packed newtype can match type safety. |
| GFE-002 | major | The Boolean inverse formula has an output for zero. | Closed: the operation contract requires a proven nonzero pivot and zero remains invalid. |
| GFE-003 | major | Backend output agreement alone would not prove canonical RREF. | Closed: structural RREF laws and idempotence are independently required. |
| GFE-004 | major | “Less buggy” could be inferred from fewer expressions or one caught mistake. | Closed: admissible safety evidence and genuine defect-rate evidence are explicitly separated. |
| GFE-005 | minor | Partial-row optimization could change traces and obscure comparison. | Closed: all row operations cover the complete row in the initial experiment. |

## Fixed point

WP-SQ-018 is admitted. There are no unresolved critical or major findings.
Rust implementation remains held for WP-SQ-019. Defect-rate, mutation,
physical, performance, reliability, and novelty claims remain deferred.
