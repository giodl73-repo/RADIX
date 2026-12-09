# Principles

## MISER-P-01: P01 Measure the resource you promise.

**Decision rule:** Allocator-requested bytes exclude allocator
  overhead, process RSS, and browser infrastructure.

**Test:** report scope and units are explicit.

## MISER-P-02: P02 Preserve meaning before saving bytes.

**Decision rule:** Missing differs from zero; historical
  identities may differ.

**Test:** field-by-field parity over edge cases.

## MISER-P-03: P03 Optimize ownership before tricks.

**Decision rule:** Removing duplicate representations may beat
  packing.

**Test:** inventory owners and lifetimes before proposing unsafe or compressed storage.

## MISER-P-04: P04 Include the work needed to obtain the representation.

**Decision rule:** Retained size can conceal
  conversion peaks.

**Test:** label direct-construction, migration, query, and serialization boundaries.

## MISER-P-05: P05 Density is an input.

**Decision rule:** Sparse storage can lose on dense data.

**Test:** none/sparse/dense cases.

## MISER-P-06: P06 Learning must survive a failed hypothesis.

**Decision rule:** Preserve regressions and failed experiments.

**Test:** tracker and raw reports retain rejected candidates and state why.

## MISER-P-07: P07 Bound the investigation.

**Decision rule:** Start with a measured owner and one simple candidate.
  Declare a stopping rule before running; park repeated diagnostics that do not produce
  an actionable structure/product decision. Keep tooling/evidence proportional to risk.

**Test:** Check that the measured owner, comparison candidate, and stopping rule appear in the experiment record.
