# WP-SQ-051 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/LLM-GROUPED-DOT.md`,
`specs/LLM-QUANTIZATION.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Distributivity proves the three-sum additive identity and the fourth interaction sum exactly. |
| Information Theory Auditor | pass | Squarebit and packed bitplane inputs both carry two bits per index. |
| Computer Architecture Realist | pass | The conventional control receives identical factorization; only sensing/extraction remains distinct and unweighted. |
| Device Physics Reviewer | defer | No axis-sensing or packed-extraction circuit cost is supplied. |
| Experimental Methodologist | pass | Exhaustive vectors, interaction, density extremes, invalid input, overflow, and explicit null controls discriminate the claim. |
| Prior-Art & Novelty Auditor | pass | Bitplane and groupwise low-bit accumulation are treated as conventional controls, with no novelty claim. |
| Reliability Steward | pass | Empty groups and invalid packed indices fail, and every signed aggregation path is checked. |
| Algorithm Researcher | pass | Group factoring tests the reusable dot-product primitive while preventing a baseline weakened by per-weight decode. |
| ISA & Compiler Designer | defer | No vector instruction, packing width, fused reduction, or target ABI is yet modeled. |
| Notation & Semantics Editor | pass | Per-weight multiplication, shared coefficient multiplication, subset sums, and result additions are distinct. |
| Citation & Evidence Editor | pass | This wave advances a mathematical identity and local experiment; prior LLM context remains sourced separately. |
| Benchmark Numeracy Checker | pass | The exhaustive denominator is 256 length-four vectors and data-dependent sums are separately counted. |
| Research Integrity & Provenance | pass | Fixed activations, exact indices, coefficients, and trace outputs are required in tests. |
| Fault & Security Boundary | defer | External tensor parsing, data-dependent timing leakage, and hostile metadata remain later work. |
| Library Maintainer | pass | The grouped API can extend the existing quantization module without changing prior results. |
| Research Panel | pass | The design is capable of producing the likely null result that factoring belongs equally to ordinary two-bit planes. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LGD-001 | critical | Comparing factored Squarebit against per-weight packed INT2 would manufacture an advantage. | Closed: packed bitplanes use the identical shared-sum identity. |
| LGD-002 | major | Interaction might be omitted for arbitrary codebooks. | Closed: nonseparable codebooks receive a fourth `x AND y` sum and coefficient product. |
| LGD-003 | major | Sparse coordinate patterns could hide data-dependent work. | Closed: all-zero, all-one, mixed, and exhaustive vectors retain subset-addition counts. |
| LGD-004 | major | Invalid packed values might alias valid two-bit states. | Closed: every packed value is validated in `0..=3` before tracing. |
| LGD-005 | major | Mathematical operation counts could become runtime claims. | Closed: every field is unweighted and physical interpretation remains held. |
| LGD-006 | minor | Empty groups make per-group fixed work ambiguous. | Closed: empty input is rejected rather than assigned artificial coefficient work. |

## Fixed point

WP-SQ-051 is admitted. There are no unresolved critical or major findings.
WP-SQ-052 may implement checked direct, axis, packed-bitplane, and interaction
grouped dot products. Model quality, coefficient fitting, optimized kernels,
physical performance, security, reduced-error, and novelty claims remain held.
