# Pitfalls

- **F01 size_of is not owned heap usage.** It excludes Vec elements and String buffers.
  Countermeasure: inspect capacities and measure allocations at the stated boundary.
- **F02 An Option payload lives inline.** Rarely present large payloads still increase
  every row's stride. Countermeasure: measure separate sparse payload storage including slots.
- **F03 Boxing can move cost, not remove it.** Pointers, allocation overhead, and locality
  can erase savings. Countermeasure: compare total workload memory and query performance.
- **F04 A compressed file is not a compact runtime.** Decompression and parsing can overlap.
  Countermeasure: retain peak timelines and identify duplicate parsed/source representations.
- **F05 Interning unique values adds a table.** Countermeasure: measure cardinality and lifetimes first.
- **F06 A tiny Rust heap does not imply a tiny browser.** Countermeasure: record browser,
  renderer, JS, and WASM metrics independently without subtracting a baseline from acceptance.
  [EXP011](../evidence/EXP-011.md) preserves a concrete counterexample: reproducible
  native/WASM component savings coexist with mixed whole-browser peak directions.
- **F07 A digest is not a proof of equality.** Countermeasure: compare rows and missing bits;
  digest is a reproducibility aid, not cryptographic attestation.
- **F08 A median can hide noise and regressions.** Countermeasure: commit raw runs, alternate
  variants, and inspect query cost as well as retained and peak bytes.

- **F09 Cloning a baseline can erase its spare capacity.** Vec::clone may construct
  a tightly sized buffer. Countermeasure: measure original direct construction;
  do not optimize the baseline accidentally while preparing the comparison.

- **F10 Compact append-only stores can grow during refresh.** Countermeasure: test
  present/absent replacement, remove and window eviction; count live records, growth
  capacity and owned strings separately, and repair back-references on swap removal.

- **F11 Shared Cargo output can conceal a worktree switch.** EXP010's second WASM
  build reused an older core artifact across workspace roots with relative paths
  and older candidate source mtimes. Missing candidate APIs exposed the mismatch.
  Countermeasure: prefer source-specific target directories when comparing roots;
  otherwise explicitly rebuild workspace crates and retain the compiler's actual
  source paths, clean revision, lock, features and output hashes. A clean Git status
  alone does not prove the compiler rebuilt the intended dependency graph.


- **F12 Copy-elimination can change input semantics.** EXP018 exposed differences
  from custom typed-array iterators/getters and actual Chromium rejection of valid
  resizable WebCrypto input views, despite Node checks passing. Countermeasure:
  compare exact bytes/offsets, detached/out-of-bounds/shared/resizable cases, mutation
  and transfer timing, and native errors in the actual browser; preserve constructor
  copy behavior wherever a view is not semantically equivalent.

- **F13 Less cumulative allocation does not prove a lower process peak.** EXP017
  identified11.07MiB temporary digest inputs by8; EXP018 removed the extra ordinary
  JS copy but failed both normal private-peak comparisons. Countermeasure: declare
  component versus whole-workload success criteria before measuring, retain every
  raw pair and semantic failure, and reverse trials that miss the adoption gate.
  Collection scheduling is a possible confounder here, not an established cause.

## Comparing source variants with a shared Cargo target cache

EXP037's first resumed B checks reused A and produced the identical executable.
Source directories and successful test exit codes alone did not qualify the variant.
Use isolated target caches for changed representations, retain compile/source/bin
hashes, and reject identical binaries before measuring an expected layout change.
This incident does not establish the exact Cargo fingerprint mechanism.
