---
skill: roles-check
topic: icelines-mutable-query
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# Actual mutable Constraint replay review

Single agent applying six local role lenses; no independent reviewers. Scope:
EXP009, query-specific manifest/lock, shared RowRef/core binding, actual evaluator
calls, historical identity reference data, validator and native replay evidence.

| ID / role | Finding | Severity / state | Reference | Resolution / condition |
|---|---|---|---|---|
| L1 layout | Existing mutable tables and slots must not be forked | P3 verified | lifecycle/RowRef modules | Reuse unchanged mutable implementation |
| L2 layout | Core trait implementation must remain one shared mapping | P3 verified | sparse_core_trait.rs | Mechanically unchanged extraction; core-read probe regression gate |
| L3 layout | All-corpus identity map is harness reference data, not an efficient production cache | P3 documented | README / identity policy | No identity/LRU or resource claim; actual repository still separate |
| M1 measure | New consumer graph must not replace historical experiment pins | P2 resolved | three manifests/locks | Separate PR112 probe; original/core-read consumer revisions preserved |
| M2 measure | Native semantic replay cannot establish browser savings | P3 documented | spec and report boundary | No timing/allocation benchmark; unchanged browser criterion |
| M3 measure | Complete clean-source replay and raw results are required | P2 resolved | EXP009 report/custody | Commit producer, replay all81 states, preserve logs/digests |
| S1 safety | Historical identities cannot be shared only by player ID | P2 resolved | BTreeMap full keys / synthetic same-ID test | Player/season/type identity borrows; test contrasting countries |
| S2 safety | Tampered row counts can overflow the validator multiplication | P2 resolved | checked_mul and negative checker test | Reject usize overflow without panic |
| S3 safety | Removed/evicted keys and owner-slot repairs must hold during real queries | P3 verified | cached_states / check | Explicit absent-key assertions, full JSON and owner/index validation |
| C1 consumer | Query semantics must come from the real consumer crate | P3 verified | Constraint matches/matches_read | No local formula/evaluator copy; PR112 independent golden remains |
| C2 consumer | Actual providers lack acquired game lines/career histories | P2 resolved | NoData metadata and synthetic provider unit | Real missing-provider paths labeled; positive cases explicitly synthetic |
| C3 consumer | Contracts are absent from real corpus, carried as borrows in unit cases | P3 documented | contract pointer equality / README | Do not claim new contract predicates or acquired contract coverage |
| T1 teach | Complete ordered matching keys differ from stat ranking | P3 documented | sorted full keys / query digest | Describe identity-aware filter results, not a new ranking algorithm |
| T2 teach | Restoration must reproduce counts and digests | P3 verified | report validator | Compare cached refresh/restore/restore-window rows and query outputs |
| T3 teach | Sparse storage can lose at dense occupancy | P3 documented | EXP004 reference / README | No universal sparse recommendation from semantic parity |
| K1 keeper | All three probes/root must remain validated after shared-source extraction | P2 resolved | validation logs | Run fmt/Clippy/tests/check; retain failures/recovery if any |
| K2 keeper | Source/consumer/manifest/lock/input provenance must identify replay | P3 verified | metadata checks and dependency revision test | All five direct consumer dependencies match reported revision |
| K3 keeper | Actual production adoption remains unfinished | P3 tracked | MISER-010 / next gates | Public references/repository/rosters/reports/native-WASM/export/browser remain |

Three amendments: isolate the PR112 graph and reject historical commands; use full
historical keys with explicit real/synthetic provider boundaries; enforce overflow-
safe checker coverage/restoration and retain clean-source raw evidence.
Six P2 resolved, zero P1/P2 open; 12 P3 verified/documented/tracked. Scoped verdict: APPROVED-WITH-CONDITIONS for native semantic binding only. All 81 clean-source checkpoints, 273 constraints, 70 test executions, root/three-probe fmt/Clippy, schema, positive validator and eight negative command checks pass. Raw results/custody identify producer ea5c82598fd143105c51b0b84fabec8c71164136. An initial missing report_context initializer and successful recovery are preserved. Future actual repository/public-reference/native-WASM/browser acceptance remains a condition of production adoption, not of this scoped result. No merge/deployment or resource acceptance implied.
