# Compositional language encoding reference wave

WP-SQ-074 implements the bounded Rust reference admitted by WP-SQ-073.

- [Work package](WORK-PACKAGE.md)
- [Role review](ROLE-REVIEW.md)
- [Specification](../../../specs/COMPOSITIONAL-LANGUAGE-ENCODING.md)

The implementation now provides:

- the full 64-meaning navigation corpus and 128-meaning/two-template event
  corpus in `src/compositional_language_encoding.rs`;
- semantic-first IID, lexical-recombination, cross-feature, and event
  template-transfer splits with train-atom and pairwise-coverage validation;
- exact `DimBit<N>` product states, packed-feature aliases, factored and whole
  one-hot controls, and deterministic factored/whole dense learned controls;
- a benchmark/report CLI in `src/bin/compositional_language_encoding_report.rs`
  with bounded `--quick` diagnostics and `--reproduce-against REPORT.txt`
  second-process admission checks that bind source, executable, build, host,
  corpus custody, split custody, and model hyperparameters.

The final accepted pair classifies the lane as **semantic-only** under benchmark
identity
`747342d6f7426cfb715ad04adb3e6b0f5712471f79917467f9925082efcc345d`.
Factorization is useful; Squarebit ties ordinary packed features exactly.
