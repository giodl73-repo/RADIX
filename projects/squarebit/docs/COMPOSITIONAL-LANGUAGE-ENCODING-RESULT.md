# Compositional Language Encoding Result

Status: **accepted, semantic-only**

The bounded Rust reference for WP-SQ-074 is implemented in
`src/compositional_language_encoding.rs` with the report CLI
`src/bin/compositional_language_encoding_report.rs`.

## Retained reports

- quick diagnostic:
  `target/research/compositional-language-encoding/compositional_language_encoding_quick.txt`
- accepted pass one:
  `target/research/compositional-language-encoding/compositional_language_encoding_accepted_pass_1.txt`
- accepted pass two:
  `target/research/compositional-language-encoding/compositional_language_encoding_accepted_pass_2.txt`

The accepted pair binds benchmark identity
`747342d6f7426cfb715ad04adb3e6b0f5712471f79917467f9925082efcc345d`.

## Current outcome

Both accepted reports classify the lane as **semantic-only**:

- `PRODUCT-STATE` and `PACKED-FEATURES` tie exactly by alias design.
- `FACTORED-ONE-HOT` and `FACTORED-DENSE@16` match product/packed on every
  frozen lexical and cross-feature holdout in both corpora.
- `WHOLE-ONE-HOT` and `WHOLE-DENSE@16` collapse to zero exact holdout accuracy
  on those unseen complete combinations.
- Navigation edit locality remains more compact for product/packed than the
  whole-symbol controls, but packed alias blocks any Squarebit-specific claim.

The decision components are therefore:

- factorization useful: **true**
- Squarebit-specific: **false**
- semantic only: **true**
- report acceptance: **accepted**

## Boundary

This is a synthetic semantic-encoding result only. It does **not** support
claims about open-vocabulary NLP, tokenization, ambiguity, LLM quality, or
hardware advantage.

The learned sweep stays fixed at `4/8/16` dimensions with one deterministic
full-batch `f64` optimizer. Smaller dense sizes remain retained diagnostics;
the frozen decision owner is `d16`, not a post-hoc tuned dimension.

## Conclusion

Explicit semantic factorization is useful for these systematic synthetic
holdouts. It is not Squarebit-specific: ordinary packed features and strong
factored controls reproduce the same result.
