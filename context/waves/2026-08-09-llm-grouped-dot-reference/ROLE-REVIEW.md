# WP-SQ-052 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/llm_quantization.rs`,
`tests/llm_quantization.rs`, `specs/LLM-GROUPED-DOT.md`, and
`docs/LLM-APPLICATIONS.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Direct, additive, packed-bitplane, and interaction outputs satisfy the frozen distributive identities. |
| Information Theory Auditor | pass | Squarebit and packed controls retain equal two-bit capacity per index. |
| Computer Architecture Realist | pass | Both representations receive the same factoring; axis sensing and packed extraction remain the only distinct unweighted access fields. |
| Device Physics Reviewer | defer | The model contains no measured cost for either access primitive. |
| Experimental Methodologist | pass | All 256 length-four vectors, density extremes, nonseparable interaction, invalid packed values, empty groups, and overflow are controlled. |
| Prior-Art & Novelty Auditor | pass | The shared factoring is not claimed as novel or Squarebit-exclusive. |
| Reliability Steward | pass | Packed inputs validate before work, empty groups fail explicitly, and all potentially overflowing aggregations are checked. |
| Algorithm Researcher | pass | The reference finds a useful low-bit transform and a Squarebit-specific null result against the strongest baseline. |
| ISA & Compiler Designer | defer | No SIMD lane organization, popcount/dot instruction, packing density, or fused reduction is modeled. |
| Notation & Semantics Editor | pass | Subset additions, coefficient products, per-weight products, and output additions remain distinct. |
| Citation & Evidence Editor | pass | The result is labeled implemented and does not extend external LLM claims. |
| Benchmark Numeracy Checker | pass | `4^4 = 256`; additive paths use three fixed products, interaction uses four, and density-dependent additions are reported. |
| Research Integrity & Provenance | pass | The test oracle correction from 88 to 84 is preserved by the final exact fixture and both independent paths. |
| Fault & Security Boundary | defer | Data-dependent execution leakage and hostile external tensor metadata remain later work. |
| Library Maintainer | pass | The API extends the typed module and rejects malformed inputs without partial traces. |
| Research Panel | pass | The negative comparison prevents group factoring from being misattributed to dimensional hardware. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LGDR-001 | critical | A factored-versus-unfactored comparison could survive into interpretation. | Closed: exhaustive axis and packed paths have identical arithmetic counts and outputs. |
| LGDR-002 | major | Packed values above three could contaminate partial counts. | Closed: the complete packed group validates before any aggregation. |
| LGDR-003 | major | Data density could be hidden behind one average. | Closed: zero, corner, mixed, and exhaustive cases expose conditional subset additions. |
| LGDR-004 | major | Large signed values could wrap group sums or coefficient products. | Closed: checked `i128` paths return `ArithmeticOverflow` in direct and factored controls. |
| LGDR-005 | major | Reduced multiplication count could be called a Squarebit win. | Closed: packed bitplanes obtain exactly the same three-product additive result. |
| LGDR-006 | minor | A hand oracle initially stated 88 for the interaction fixture. | Closed: direct arithmetic and interaction independently agree on the corrected exact result 84. |

## Fixed point

WP-SQ-052 is admitted. There are no unresolved critical or major findings. The
reference establishes useful groupwise low-bit factoring but falsifies its
Squarebit-specific algorithmic advantage against conventional bitplanes. A
remaining claim requires a sourced kernel or hardware model that prices axis
access, packed extraction, movement, reductions, and metadata. Model-quality
claims additionally require versioned real tensors and evaluation data.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (177 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
