---
skill: roles-check
topic: browser-process
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# Whole-browser sparse comparison review

One agent applies six lenses. Scope approval covers the opt-in build and faithful
experiment evidence, not the failed 250 MiB resource criterion or default adoption.
Layout checks ownership scope; measure checks isolation/counters; safety checks
artifacts/process ownership; consumer checks workload; teach checks interpretation;
keeper checks reproducibility and open tasks. Three findings per lens follow.

| ID / lens | Finding | Severity / state | Evidence / resolution |
|---|---|---|---|
| L1 layout | Native savings are not whole-browser savings | P2 resolved | Four raw OS runs; mixed directions reported without extrapolation |
| L2 layout | Sparse owner still retains source packages and omits unused full-repo structures | P3 documented | EXP010 boundary retained; no full roster/Tier2 claim |
| L3 layout | JS backing stores and heap capacity are different from live Rust rows | P3 verified | Separate diagnostic/CDP categories and WASM capacity, no additive sum |
| M1 measure | Frontend/data differences would confound the trial | P2 resolved | One clean source; only four identity/WASM files differ, full package bytes match |
| M2 measure | Selecting the best sparse sample would conceal regression | P2 resolved | Prespecified default/sparse/sparse/default series, all four reports and traces |
| M3 measure |100 ms request is not achieved cadence | P3 documented | All82 phases present; actual maximum 925–1008 ms gaps and peak limitations retained |
| S1 safety | Build option must record the selected backend | P2 resolved | Explicit flag, build-info features, actual standard build matches measured WASM |
| S2 safety | Sampling must exclude unrelated user browsers | P3 verified | Unchanged owned-tree/lifetime sampler; isolated headless root, no user profile mutation |
| S3 safety | Artifact identity must cover raw bytes and clean source | P3 verified | Shell/package verifier, complete inventories, source and compressed raw hashes |
| C1 consumer | Smaller workloads cannot satisfy this gate | P2 resolved | All75 packages, eight windows, both imports, 20 warm queries and restart in all runs |
| C2 consumer | Fixed budget still fails | P3 tracked / adoption condition | All four private/working-set comparisons fail; no baseline subtraction or default switch |
| C3 consumer | Desktop headless results cannot certify Android | P3 tracked | Device testing remains deferred; launch/viewport/version scopes explicit |
| T1 teach | Mixed pair directions do not establish a general regression or gain | P3 documented | Two pairs show no repeatable reduction; no speed/general statistical claim |
| T2 teach | Forced GC cannot become a normal-mode result | P2 resolved | Separate fifth run, excluded from normal table and target conclusion |
| T3 teach | Startup already exceeds the target before explicit data loading | P3 verified | Phase-level counter ranges; broader memory attribution is the next task |
| K1 keeper | Source code and evidence claims need separate identities | P3 verified | Consumer c92d4e00, protocol 7845d0d, exact sampler/source hashes and build receipts |
| K2 keeper | Setup failures must survive recovery | P3 verified | Offline npm and pre-browser missing-parent logs retained; fresh r2 outputs |
| K3 keeper | Completion must not close broader adoption | P3 tracked | MISER-004/010 remain in progress; MISER-011 planned; no merge/publication |

All six P2 are resolved within this scope. Conditions remain full browser/resource,
broader repository/rich-data adoption and Android acceptance. The resource gate is
failed; approval of an honest experiment does not approve that gate.

Three amendments: add explicit backend metadata to the product build; require
identical verified artifacts and all raw ABBA outcomes; keep attribution GC separate
and create a concrete follow-up instead of relaxing the 250 MiB criterion.
