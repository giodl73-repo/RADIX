# WP-SQ-054 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/llm_tensor_fit.rs`,
`src/bin/llm_tensor_fit.rs`, `tests/llm_tensor_fit.rs`,
`specs/LLM-TENSOR-FIT.md`, and `docs/LLM-TENSOR-FIT-RESULT.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Projection satisfies the additive identity and error ordering is checked against the unrestricted optimum. |
| Information Theory Auditor | pass | Both codebooks retain four states; the result concerns distortion, not added capacity. |
| Computer Architecture Realist | defer | Reconstruction fitness supplies no kernel, movement, extraction, or axis-sensing cost. |
| Device Physics Reviewer | defer | No device property is tested. |
| Experimental Methodologist | pass | The source and sample were frozen before download; all 6,144 declared groups are retained, including poor fits. |
| Prior-Art & Novelty Auditor | pass | The implementation makes no novelty claim for scalar quantization or constrained projection. |
| Reliability Steward | pass | Digest, safetensors structure, BF16 finiteness, shape, grouping, counts, and arithmetic fail closed. |
| Algorithm Researcher | pass | A 0.8866-point energy-normalized penalty supports a stronger constrained-fit test without implying model quality. |
| ISA & Compiler Designer | defer | No model format, kernel ABI, instruction selection, or vector implementation beyond analysis ingestion is proposed. |
| Notation & Semantics Editor | pass | Residual, unrestricted SSE, fixed projection, reassignment, energy denominator, and penalty remain separate. |
| Citation & Evidence Editor | pass | Model identity, immutable revision, digest, license, and local result custody are recorded. |
| Benchmark Numeracy Checker | pass | 12 tensors x 2 sizes x 256 groups = 6,144 groups; raw SSE/energy sums reproduce every aggregate. |
| Research Integrity & Provenance | pass | Selection is value-independent and raw weights remain in ignored target storage. |
| Fault & Security Boundary | pass | Maintained safe parsing, exact digest verification, bounded declared tensors, and malformed/truncated controls constrain ingestion. |
| Library Maintainer | pass | Pure fitting is independent of the binary adapter; direct dependency versions and public result types are explicit. |
| Research Panel | pass | The result falsifies typical exact separability while retaining a modest approximate-fit result and all held claims. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LTFR-001 | critical | Approximate fitness could be reported as exact two-axis structure. | Closed: zero groups meet `1e-6`, and typical exact separability is explicitly falsified. |
| LTFR-002 | major | Projection penalty could be presented as the optimal constrained penalty. | Closed: it is labeled an upper bound; joint constrained optimization remains next. |
| LTFR-003 | major | Aggregate percentages could average incompatible group ratios. | Closed: SSE and energy are summed before division; residual distributions retain group denominators. |
| LTFR-004 | major | One aggregate could hide architecture sensitivity. | Closed: group-size, layer, projection, and every tensor-size pair remain reported. |
| LTFR-005 | major | A mutable or corrupted model could silently change results. | Closed: the full revision, byte length, and exact SHA-256 are checked and recorded. |
| LTFR-006 | major | Reconstruction could be promoted to perplexity or runtime. | Closed: activation, tokenizer, corpus, full quantization, kernel, and hardware claims remain held. |
| LTFR-007 | minor | Reassignment recovery could be hidden behind fixed projection. | Closed: fixed penalty is 0.9797 points and reassigned penalty is separately 0.8866 points. |

## Fixed point

WP-SQ-054 is admitted. There are no unresolved critical or major findings. The
trained-weight result supports further testing of approximate additive
codebooks but falsifies exact separability as typical in this sample. The next
fair mathematical control is a globally optimized constrained additive fitter;
only afterward should a separately reviewed whole-model/perplexity wave begin.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (183 integration + 3 adapter tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
