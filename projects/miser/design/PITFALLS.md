# Pitfalls

The entries retain established countermeasures. OPEN identifies a case without a separate closure record.

## MISER-PF-01: F01 size_of is not owned heap usage.

**Pattern:** size_of is not owned heap usage.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** It excludes Vec elements and String buffers.

**Countermeasure:** inspect capacities and measure allocations at the stated boundary.

**Status:** OPEN

## MISER-PF-02: F02 An Option payload lives inline.

**Pattern:** An Option payload lives inline.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Rarely present large payloads still increase
  every row's stride.

**Countermeasure:** measure separate sparse payload storage including slots.

**Status:** OPEN

## MISER-PF-03: F03 Boxing can move cost, not remove it.

**Pattern:** Boxing can move cost, not remove it.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Pointers, allocation overhead, and locality
  can erase savings.

**Countermeasure:** compare total workload memory and query performance.

**Status:** OPEN

## MISER-PF-04: F04 A compressed file is not a compact runtime.

**Pattern:** A compressed file is not a compact runtime.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Decompression and parsing can overlap.

**Countermeasure:** retain peak timelines and identify duplicate parsed/source representations.

**Status:** OPEN

## MISER-PF-05: F05 Interning unique values adds a table.

**Pattern:** Interning unique values adds a table.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Interning unique values adds a table.

**Countermeasure:** measure cardinality and lifetimes first.

**Status:** OPEN

## MISER-PF-06: F06 A tiny Rust heap does not imply a tiny browser.

**Pattern:** A tiny Rust heap does not imply a tiny browser.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** A tiny Rust heap does not imply a tiny browser.

**Countermeasure:** record browser,
  renderer, JS, and WASM metrics independently without subtracting a baseline from acceptance.


**Evidence:** [EXP011](../evidence/EXP-011.md) preserves a concrete counterexample: reproducible
  native/WASM component savings coexist with mixed whole-browser peak directions.

**Status:** OPEN

## MISER-PF-07: F07 A digest is not a proof of equality.

**Pattern:** A digest is not a proof of equality.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** A digest is not a proof of equality.

**Countermeasure:** compare rows and missing bits;
  digest is a reproducibility aid, not cryptographic attestation.

**Status:** OPEN

## MISER-PF-08: F08 A median can hide noise and regressions.

**Pattern:** A median can hide noise and regressions.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** A median can hide noise and regressions.

**Countermeasure:** commit raw runs, alternate
  variants, and inspect query cost as well as retained and peak bytes.

**Status:** OPEN

## MISER-PF-09: F09 Cloning a baseline can erase its spare capacity.

**Pattern:** Cloning a baseline can erase its spare capacity.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Vec::clone may construct
  a tightly sized buffer.

**Countermeasure:** measure original direct construction;
  do not optimize the baseline accidentally while preparing the comparison.

**Status:** OPEN

## MISER-PF-10: F10 Compact append-only stores can grow during refresh.

**Pattern:** Compact append-only stores can grow during refresh.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** Compact append-only stores can grow during refresh.

**Countermeasure:** test
  present/absent replacement, remove and window eviction; count live records, growth
  capacity and owned strings separately, and repair back-references on swap removal.

**Status:** OPEN

## MISER-PF-11: F11 Shared Cargo output can conceal a worktree switch.

**Pattern:** Shared Cargo output can conceal a worktree switch.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** EXP010's second WASM
  build reused an older core artifact across workspace roots with relative paths
  and older candidate source mtimes. Missing candidate APIs exposed the mismatch.

**Countermeasure:** prefer source-specific target directories when comparing roots;
  otherwise explicitly rebuild workspace crates and retain the compiler's actual
  source paths, clean revision, lock, features and output hashes. A clean Git status
  alone does not prove the compiler rebuilt the intended dependency graph.

**Status:** OPEN

## MISER-PF-12: F12 Copy-elimination can change input semantics.

**Pattern:** Copy-elimination can change input semantics.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** EXP018 exposed differences
  from custom typed-array iterators/getters and actual Chromium rejection of valid
  resizable WebCrypto input views, despite Node checks passing.

**Countermeasure:** compare exact bytes/offsets, detached/out-of-bounds/shared/resizable cases, mutation
  and transfer timing, and native errors in the actual browser; preserve constructor
  copy behavior wherever a view is not semantically equivalent.

**Status:** OPEN

## MISER-PF-13: F13 Less cumulative allocation does not prove a lower process peak.

**Pattern:** Less cumulative allocation does not prove a lower process peak.

**Domain:** Memory and performance measurement.

**Why it is hard to catch:** EXP017
  identified11.07MiB temporary digest inputs by8; EXP018 removed the extra ordinary
  JS copy but failed both normal private-peak comparisons.

**Countermeasure:** declare
  component versus whole-workload success criteria before measuring, retain every
  raw pair and semantic failure, and reverse trials that miss the adoption gate.
  Collection scheduling is a possible confounder here, not an established cause.

**Status:** OPEN

## Comparing source variants with a shared Cargo target cache

EXP037's first resumed B checks reused A and produced the identical executable.
Source directories and successful test exit codes alone did not qualify the variant.
Use isolated target caches for changed representations, retain compile/source/bin
hashes, and reject identical binaries before measuring an expected layout change.
This incident does not establish the exact Cargo fingerprint mechanism.
