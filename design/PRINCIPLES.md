# Principles

- **P01 Measure the resource you promise.** Allocator-requested bytes exclude allocator
  overhead, process RSS, and browser infrastructure. Test: report scope and units are explicit.
- **P02 Preserve meaning before saving bytes.** Missing differs from zero; historical
  identities may differ. Test: field-by-field parity over edge cases.
- **P03 Optimize ownership before tricks.** Removing duplicate representations may beat
  packing. Test: inventory owners and lifetimes before proposing unsafe or compressed storage.
- **P04 Include the work needed to obtain the representation.** Retained size can conceal
  conversion peaks. Test: label direct-construction, migration, query, and serialization boundaries.
- **P05 Density is an input.** Sparse storage can lose on dense data. Test: none/sparse/dense cases.
- **P06 Learning must survive a failed hypothesis.** Preserve regressions and failed experiments.
  Test: tracker and raw reports retain rejected candidates and state why.

- **P07 Bound the investigation.** Start with a measured owner and one simple candidate.
  Declare a stopping rule before running; park repeated diagnostics that do not produce
  an actionable structure/product decision. Keep tooling/evidence proportional to risk.
