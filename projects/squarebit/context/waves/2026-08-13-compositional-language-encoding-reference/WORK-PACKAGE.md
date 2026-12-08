# WP-SQ-074: compositional language encoding reference

## Objective

Implement the smallest complete Rust reference that satisfies WP-SQ-073:
deterministic synthetic corpora, semantic-first splits, exact product/packed
alias custody, strong factored and whole controls, deterministic dense learned
controls, canonical text reports, and second-process admission gates.

## Delivered

- `src/compositional_language_encoding.rs`:
  - exact 64-meaning navigation and 128-meaning/two-template event corpora;
  - semantic-first IID, lexical-recombination, cross-feature, and template
    transfer splits with atom coverage, pairwise coverage, and leakage checks;
  - exact product-state and packed-feature round trips plus factored/whole
    one-hot, factored dense, and whole dense encoders;
  - deterministic full-batch `f64` decoder training, fixed `4/8/16` dense
    sweep, fail-closed nonfinite loss handling, explicit payload/parameter/temp
    accounting, edit locality, alignment, and timing metrics;
  - canonical report serialization, parsing, decision recomputation, alias
    validation, and second-process semantic-result checks. Timing remains
    descriptive because it is not part of the semantic classification.
- `src/bin/compositional_language_encoding_report.rs`: report CLI with default
  accepted mode, explicit `--quick` held diagnostics, and
  `--reproduce-against REPORT.txt` for second-process admission.
- `tests/compositional_language_encoding.rs` plus module-internal report and
  reproduction tests.

## Held

- any admitted semantic-language result before a release-mode report is
  reproduced by a second independent accepted process;
- any claim that the result says more than synthetic semantic encoding;
- any Squarebit-specific claim while packed alias ties product exactly.

## Exit gate

- repository validation passes;
- the retained quick diagnostic remains held;
- at least one accepted release pass is retained under `target/research/`;
- one second independent accepted report reproduces all non-timing fields,
  alias records, learned outputs, and classification;
- no unresolved critical or major post-implementation finding remains.

## Current disposition

The final accepted pair classifies the lane as semantic-only: product/packed,
factored one-hot, and factored dense `d16` survive the lexical and
cross-feature holdouts in both corpora, while whole controls fail
systematically. Product and packed remain exact aliases, so no
Squarebit-specific language advantage is admitted.
