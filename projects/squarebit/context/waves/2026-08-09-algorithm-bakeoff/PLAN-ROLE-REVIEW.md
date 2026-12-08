# Algorithm Roadmap Role Review

Date: 2026-08-09

Artifact reviewed: `docs/ALGORITHM-ROADMAP.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | finding closed | Sorting and binary search require a total order; the plan now requires that imposed order to be declared separately from the Boolean-lattice partial order. |
| Information Theory Auditor | pass | No capacity or asymptotic gain follows from four states alone. |
| Computer Architecture Realist | finding closed | Comparing with separately addressed bits alone was too weak; packed words, radix-4, SIMD/bit-slicing, and word-wide CAS are now mandatory controls. |
| Experimental Methodologist | pass | Claim rungs, controls, phases, null-result retention, and promotion rules are preregistered. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-002 must map primary technical prior art before novelty language is allowed. |
| Reliability Steward | finding closed | Atomicity now includes retry, contention, torn-axis, fault, and correction accounting; ABA is required by the atomicity specification. |
| Algorithm Researcher | finding closed | Each track now names the primitive it might exploit and its expected null result or strongest competing technique. |
| ISA & Compiler Designer | finding closed | Atomic operations must state lowering and memory order; native-looking operations cannot hide locks or loops. |
| Benchmark Numeracy Checker | pass | The plan uses a cost vector and bars unsourced scalar scores. |
| Research Integrity & Provenance | pass | Higher claim levels require new evidence; null and negative results remain visible. |

## Central decision on atomicity

Two-coordinate atomic transition is worth elevating to a primary research
track. It increases the state expressivity of a single-cell atomic transition
relative to a one-bit cell. It does **not** exceed the logical expressivity of
ordinary word CAS. The discriminating hypothesis is lower implementation cost
or useful native conditional-axis behavior under matched linearizability and
memory-order semantics.

## Plan fixed point

The roadmap has no unresolved critical or major finding. The prior-art defer
is owned by WP-SQ-002 and blocks novelty language, not specification work.
