---
skill: roles-check
topic: icelines-core-catalog-binding
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# Actual catalog binding review

Scope: EXP-008 spec, separate icelines-read manifest, shared mutable RowRef/store,
actual IceLines trait/catalog/filter calls, and provenance. Six local roles are
single-agent review lenses, not independent agents. Validation is complete for the bounded native semantic binding.

| ID / role | Finding | Severity / state | Reference | Remedy |
|---|---|---|---|---|
| L1 layout | Existing mutable store is reused without a parallel implementation | P3 verified | sparse_core_read.rs / lifecycle | Keep table/slot logic shared |
| L2 layout | Generic catalog calls use lazy typed references | P3 verified | SeasonStatsRead impl | Do not build an owned row for catalog evaluation |
| L3 layout | Full-row materialization occurs in parity checks only | P3 documented | check | No query memory claim from this harness |
| M1 measure | Changing old dependencies would invalidate prior experiment provenance | P2 resolved | separate manifest/lock | Old lock unchanged; 100 non-consumer records identical |
| M2 measure | New consumer must not emit reports labeled with old SOURCE | P2 resolved | core_read_command | Separate binary accepts only core-read |
| M3 measure | New semantic report needs actual successful replay | P2 resolved | evidence/EXP-008.md | 81 clean-revision checkpoints retained in exp008 report/custody |
| S1 safety | Every payload accessor preserves Option and original types | P3 verified | trait impl | No narrowing or missing-to-zero conversion |
| S2 safety | Removal and eviction can invalidate slots or move row owners | P3 verified | cached_states / check | Verify typed rows, JSON, index/owner invariants after mutations |
| S3 safety | Season ties require full keys when comparing order | P3 verified | sorting in check | Same initial full-key order; compare full-key vectors |
| C1 consumer | Actual stat/filter/sort implementation is called without formula copies | P3 verified | StatId / parse_filter_expr | Preserve independent legacy oracle in consumer PR111 |
| C2 consumer | Full identity/contract executor and repository are not migrated | P3 tracked | README / pulse12 | MISER-010 stays in-progress |
| C3 consumer | Native semantic parity cannot settle WASM/browser acceptance | P3 tracked | EXP-008 non-goals | Keep native/WASM/browser/device gates separate |
| T1 teach | Rich corpus coverage is partial and historically contextual | P3 documented | README / report metadata | Keep RT cache-context limitation and hashes |
| T2 teach | Dense enrichment is synthetic | P3 documented | unit test | Never equate it with measured report density |
| T3 teach | Old sparse density regression still matters | P3 documented | EXP004 / README | No universal sparse-storage recommendation |
| K1 keeper | Exact source and lock must identify candidate graph | P3 verified | dedicated manifest/report | Retain consumer/lab commits and both hashes |
| K2 keeper | Root and both adapter checks must pass | P2 resolved | validation logs | 48 tests, root/both adapter fmt/Clippy, checker pass; logs retain failure/recovery |
| K3 keeper | PR111 CI green is distinct from merge/deployment | P3 verified | facade evidence update | Record 29 success/one skipped; leave merge separate |

Amendments: isolate the candidate dependency graph; block old report commands in
the new binary; retain full-key sorting and exact optional bits alongside typed/JSON
parity. Four P2 resolved, zero P1/P2 open; 14 P3 verified/documented/tracked. Verdict: APPROVED-WITH-CONDITIONS for native semantic binding only. Full executor/repository/native-WASM/browser acceptance remains a condition of consumer adoption, not of this scoped result. Three amendments are implemented. Command-level negative checks reject overwrite, old report commands and wrong input hashes. The initial fixture compiler failure and successful recovery are retained. Source producer 936286f109539d023fa3635e289d30e42a08ca60 and exact manifest/lock/executable/report hashes identify this replay.
