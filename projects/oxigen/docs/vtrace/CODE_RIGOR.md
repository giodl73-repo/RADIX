# Code Rigor

OX-CR-01 applies to local scripts now and future product code after its package
baseline is approved. Owner: OXIGEN maintainer; reviewer: Verification Engineer.

- Prefer functions under 60 logical lines and modules under 400 lines. Exceptions
  and complicated branching need a written reason in the relevant pulse review.
- Check process exit codes. Fail closed on missing inputs; never replace errors
  with successful empty evidence. Keep diagnostic output actionable.
- Avoid network access and modification of inspected files in foundation checks.
- Test validators with deliberately missing files and broken links, not only a
  successful checkout. Checkers establish structure, not truth of prose.
- Product Rust must pass formatting, clippy with warnings denied, and tests with
  locked dependencies. Pin the toolchain/features in each experiment protocol.
- Unsupported predicates, syntax, native effects, and ownership conversions
  must fail explicitly. No hidden clone/Arc/Box to silence Rust errors.
- Unsafe code requires explicit safety invariants and focused independent review;
  none is authorized by this foundation. Fuzz/property/compile-fail tests apply
  to supported boundaries, not as substitute proof of whole-language soundness.

## Validation profiles

| Profile | Scope | Gate |
|---|---|---|
| L0 | Current docs and scripts | Foundation checker, its adversarial self-test, `git diff --check`, same-agent role inspection |
| L1 | Foundation conventions; future component behavior | Official ROLES and PITFALL validators now; exact component/negative-test commands frozen per product package later |
| L2 | Future matched owner workflows | Independent oracle runs, all-cost trials, native debug/ejection, maintainer acceptance; deferred |

Future Rust minimums: `cargo fmt --all -- --check`,
`cargo clippy --locked --all-targets -- -D warnings`, and
`cargo test --locked --all-targets` from the selected package directory.
These are not runnable today: no Cargo manifests exist. OX-WP-001 records the
actual feature matrix and stronger gates before any product implementation.
