# WP-SQ-050 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/llm_quantization.rs`,
`tests/llm_quantization.rs`, `specs/LLM-QUANTIZATION.md`, and
`docs/LLM-APPLICATIONS.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The additive identity, coefficient derivation, interaction reconstruction, and coordinate order agree. |
| Information Theory Auditor | pass | Tests explicitly distinguish four states/two bits from 16 states/four bits and require 16 states for paired K/V indices. |
| Computer Architecture Realist | pass | Lookup, extraction, axis tests, decode arithmetic, interaction, multiplication, and accumulation remain separate unweighted counts. |
| Device Physics Reviewer | defer | No cell, sensing circuit, conditional accumulator, area, energy, or error measurement exists. |
| Experimental Methodologist | pass | Exhaustive uniform matrices, arbitrary nonseparable fixtures, capacity controls, and overflow rejection discriminate the hypothesis. |
| Prior-Art & Novelty Auditor | pass | Results are presented as a reference mapping within established quantization practice, not a new quantization algorithm. |
| Reliability Steward | pass | Coefficient derivation, reconstruction, counters, and accumulation use checked paths where overflow is possible. |
| Algorithm Researcher | pass | Exact matvec equivalence establishes semantic usability and the trace preserves a lookup-versus-axis trade rather than a winner. |
| ISA & Compiler Designer | defer | Counts do not specify SIMD packing, fused instructions, memory hierarchy, or a target kernel. |
| Notation & Semantics Editor | pass | Entry order `00,10,01,11` and ordinal order `x+2y` are explicit and tested. |
| Citation & Evidence Editor | pass | External LLM claims remain sourced in the application note; local results are labeled implemented. |
| Benchmark Numeracy Checker | pass | The retained six-element trace has consistent denominators and the exhaustive set contains exactly 256 matrices. |
| Research Integrity & Provenance | pass | The exact fixtures and all codebook coefficients are present in versioned tests. |
| Fault & Security Boundary | defer | External tensor parsing, malformed metadata, timing leakage, concurrency, and hostile models remain outside scope. |
| Library Maintainer | pass | The module is additive, const-shaped at the matvec boundary, typed, and exported without changing core algebra. |
| Research Panel | pass | The reference answers semantic feasibility while withholding model-quality and hardware claims. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LLMQR-001 | major | Arbitrary learned codebooks could be accidentally passed through additive decoding. | Closed: nonseparable codebooks return `NonSeparableCodebook`. |
| LLMQR-002 | major | Interaction decomposition could overflow while deriving signed deltas. | Closed: widened derivation narrows through a typed checked conversion. |
| LLMQR-003 | major | Different lowerings might agree only on a hand-picked matrix. | Closed: every one of 256 two-by-two uniform-index matrices agrees across all four lowerings. |
| LLMQR-004 | major | Trace fields could hide common multiply-accumulate work. | Closed: activation multiplications and accumulator additions are explicit in every lowering. |
| LLMQR-005 | major | The absence of lookup reads could be called a speed win. | Closed: added axis, interaction, and conditional work remains visible and no weights are assigned. |
| LLMQR-006 | minor | Packed ordinal order might diverge from Squarebit coordinate order. | Closed: both use `x + 2y`, with entries ordered `00,10,01,11`. |

## Fixed point

WP-SQ-050 is admitted. There are no unresolved critical or major findings. The
reference proves a semantic fit for four-state LLM weight indices and exposes a
decode tradeoff, not an LLM or architecture advantage. A later wave must use
versioned real tensors and group metadata for reconstruction-error evidence,
then a separately reviewed evaluation may measure perplexity or runtime.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (172 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
