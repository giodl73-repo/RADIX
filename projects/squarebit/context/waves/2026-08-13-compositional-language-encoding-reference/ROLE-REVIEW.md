# WP-SQ-074 Role Review

Date: 2026-08-13

Artifacts reviewed: `src/compositional_language_encoding.rs`,
`src/bin/compositional_language_encoding_report.rs`,
`tests/compositional_language_encoding.rs`,
`specs/COMPOSITIONAL-LANGUAGE-ENCODING.md`, the WP-SQ-073 specification wave,
and this reference wave.

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| Computational Linguist | pass | The lane stays inside synthetic semantic encoding: closed vocabularies, declared factors, semantic-first splits, and an explicit no-broad-NLP boundary. |
| Experimental Methodologist | pass | Navigation and event corpora, IID/lexical/cross-feature/template splits, alias custody, and structured whole-symbol failures are all retained. |
| Benchmark Numeracy Checker | pass | Exact accuracy counts, per-factor counts, payload bits, parameter bits, peak temporary bytes, and encode/decode latency remain separate with no weighted score. |
| Library Maintainer | pass | The implementation stays in safe Rust, adds bounded public exports, and keeps a single reference owner for product/packed decoder features. |
| Research Integrity & Provenance | pass | Product-state advantage is blocked unless packed alias differs, and the report parser recomputes classification rather than trusting stale derived fields. |
| Computational Linguist stakeholder | pass | The result is framed as synthetic-language structure only, not as evidence about ambiguity, pragmatics, tokenization, or general NLP competence. |
| Learned-control stability lens | pass | Dense controls use one deterministic full-batch `f64` optimizer, one preregistered `4/8/16` sweep, and fail closed on nonfinite loss. Smaller dense sizes remain reported diagnostics rather than retuned owners. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| CLER-001 | major | No second accepted process is retained yet, so the semantic-only class is still provisional. | Closed 2026-08-13: the accepted identity-matched second process reproduces corpus/split custody, non-timing metrics, aliases, learned outputs, and semantic-only classification. |
| CLER-002 | major | A report parser could trust serialized classification or alias claims without recomputing them from the retained metrics. | Closed: parsing now rebuilds custody, structural accounting, alias identity, and classification before reproduction comparison. |
| CLER-003 | major | Learned dense controls could be weakened by ad hoc dimension choice after seeing holdout scores. | Closed: the sweep is fixed at `4/8/16`, the decision owner is frozen at `d16`, and smaller sizes remain reported rather than tuned. |
| CLER-004 | major | Synthetic exact-match could be promoted as a broad language result. | Closed: the result page and wave text explicitly confine the lane to synthetic semantic encoding. |
| CLER-005 | major | Reproduction required every pairwise encode/decode micro-timing direction to match although timing does not enter the semantic classification. | Closed: timing remains reported but descriptive; reproduction binds exact non-timing metrics, learned outputs, aliases, corpus/split custody, and classification. |

## Fixed point

WP-SQ-074 is **implemented, reproduced, and accepted** as **semantic-only**.
Factorization helps both systematic synthetic corpora, but product state ties
ordinary packed features and the strong factored controls.

## Validation record

```text
cargo fmt --check                                         pass
cargo clippy --all-targets --all-features -- -D warnings  pass
cargo test --release --lib compositional_language_encoding::tests pass
cargo test --release --test compositional_language_encoding pass
cargo test --all-targets                                  pass
python C:\src\tracker\repos\standards-protocols\roles\tools\check_roles.py . pass
git diff --check                                          pass
release-mode quick diagnostic report                      pass, held at target\research\compositional-language-encoding\compositional_language_encoding_quick.txt
release-mode identity-matched accepted pair               pass
```
