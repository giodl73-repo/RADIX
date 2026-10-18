# Pulse16: actual browser sparse-storage comparison

Expose and record the opt-in product build feature, then compare default/sparse
artifacts from one clean source with the unchanged whole-browser sampler/workload.
Source c92d4e00 and protocol 7845d0d pin all 75 packages, both official archive imports,
eight resident windows, 20 warm queries and restart in four fresh ABBA browsers.

All four runs complete all 82 phases. Private peaks are 389.74/387.66/404.81/390.46 MiB
in default/sparse/sparse/default order. One pair improves 2.09 MiB; the other regresses
14.36 MiB. A repeatable whole-browser gain is not established. Every normal run fails
the unchanged 250 MiB criterion. The separate diagnostic records 14.25 MiB WASM capacity
and approximately 333 MiB private after forced GC; this is not normal acceptance.

The actual product feature build reproduces measured WASM bytes and passes 75-package
verification. TypeScript and 163 browser unit tests pass; all nine root lab tests and
fmt/Clippy/repository checks pass. Raw reports, traces, artifact/source identity,
failed setup and recovery are retained in evidence/EXP-011.md. Six-lens review approves
the evidence/opt-in scope with conditions; it does not approve resource acceptance.
MISER-004/010 remain in progress and MISER-011 tracks the next attribution work.
No merge, default switch, publication or Android claim.
