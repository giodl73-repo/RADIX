# WP-SQ-039 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/VIEW-TRACE-CORPUS.md`,
`specs/VIEW-WORKLOAD-POLICIES.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Corpus metadata and dominance do not alter canonical Boolean semantics or candidate identity. |
| Information Theory Auditor | pass | Representation metrics remain distinct from logical `ID` information and no compression claim is introduced. |
| Computer Architecture Realist | pass | Abstract events and corpus totals are not promoted to instructions, time, energy, or hardware behavior. |
| Device Physics Reviewer | defer | No physical weights, circuit model, ports, metadata storage, or device measurements are present. |
| Experimental Methodologist | pass | Exact custody, eager replay, record-order invariance, explicit objectives, and null/tie controls support a discriminating analysis. |
| Prior-Art & Novelty Auditor | pass | Trace corpora and Pareto dominance are conventional methods with no novelty claim. |
| Reliability Steward | pass | Corpus and objectives fail closed before output; every trace candidate must pass eager equivalence. |
| Algorithm Researcher | pass | Conditional frontiers narrow choices without fabricating a scalar utility or selector. |
| ISA & Compiler Designer | defer | Trace events are abstract and do not establish lowering or generated instructions. |
| Notation & Semantics Editor | pass | Origin, source locator, metric, direction, dominance, frontier, and recommendation are non-overloaded. |
| Citation & Evidence Editor | pass | Origin metadata is explicitly not authenticity or representativeness evidence. |
| Benchmark Numeracy Checker | pass | Aggregation denominator is trace count; objectives and directions are ordered and totals use checked `u128`. |
| Research Integrity & Provenance | pass | Unique IDs and source locators improve custody while preserving explicit limits on verification. |
| Fault & Security Boundary | defer | Untrusted file parsing, digest verification, timing leakage, concurrency, and adversarial traces remain outside scope. |
| Library Maintainer | pass | Typed constructors and an additive arbitrary-program bakeoff can preserve existing workload APIs. |
| Research Panel | pass | This is an appropriate prerequisite for later selection research without authorizing it prematurely. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| VTCS-001 | major | `Captured` could be misread as authenticated or representative evidence. | Closed: origin is custody metadata only; authenticity and representativeness remain unsupported. |
| VTCS-002 | major | A default direction could silently turn hits or storage into a utility assumption. | Closed: every metric is paired with an explicit minimize/maximize direction. |
| VTCS-003 | major | Aggregation could compare candidates with different semantics. | Closed: every record/candidate must equal eager observations and final state before accumulation. |
| VTCS-004 | major | Saturating totals could alter dominance. | Closed: checked `u128` addition fails the entire analysis on overflow. |
| VTCS-005 | major | A Pareto member could be reported as an automatic winner. | Closed: no rank, recommendation, probability, selected key, or scalar score is emitted. |
| VTCS-006 | major | Invalid late records could leave partial results. | Closed: complete metadata, objective, and program prevalidation precedes replay/output. |
| VTCS-007 | minor | Equal vectors might incorrectly dominate by deterministic key order. | Closed: dominance requires at least one strict improvement; equal candidates coexist. |

## Fixed point

WP-SQ-039 is admitted. There are no unresolved critical or major findings.
WP-SQ-040 may implement typed in-memory corpus custody, arbitrary-program
candidate replay, explicit objective aggregation, and conditional Pareto
frontiers. Serialization, authentication, representativeness, weights,
prediction, automatic selection, runtime, hardware, physical, atomicity,
security, reduced-defect, and novelty claims remain held.
