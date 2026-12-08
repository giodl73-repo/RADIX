---
skill: roles-check
topic: icelines-core-read-adoption
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# Actual consumer read API tracking review

Artifact: evidence/ICELINES-READ-FACADE.md, pulse11, tracker, consumer PR #111 and
its HART/FORGE/BENCH/PACE/KEEL/EDGE review. This single-agent pass applies MISER's
six local lenses to evidence/status, not independent consumer reviewers.

| ID / role | Finding | Severity / state | Reference | Remedy / condition |
|---|---|---|---|---|
| L1 layout | Read interface alone changes no storage ownership | P3 documented | facade evidence | No memory percentage attributed to PR111 |
| L2 layout | New trait does not impose MISER's 24-byte enum | P3 documented | consumer generic/dyn API | Choose and measure actual backend/handle layout later |
| L3 layout | Boxed payload witness is correctness, not an efficient candidate | P3 documented | consumer split test | Keep actual sparse backend adoption separate |
| M1 measure | Delegating legacy paths would make mutual comparison tautological | P2 resolved | producer 9af58a5d / golden custody | Retain original-engine bit/order/filter observations before production edits |
| M2 measure | 1,430 selected tests are not every hosted surface test | P3 documented | exact validation scope | Hosted CI stays a merge gate |
| M3 measure | Build debug-symbol recovery must not masquerade as resource success | P3 documented | failed/recovery logs | No runtime/browser metric measured or criterion changed |
| S1 safety | Facade lifetimes must tie references to an owner | P3 verified | core borrow doctest | Compile-fail mutation check and typed separate-owner reads pass |
| S2 safety | Storage adapters must not override domain calculations | P3 verified | private blanket extension | Data-only public trait, core-owned shared computations |
| S3 safety | Historical keys and missingness must remain typed | P3 verified | core typed-getter/oracle tests | Original payloads/scalars/slices/options retained |
| C1 consumer | Actual catalog/filter interfaces now accept the read trait | P3 verified | PR111 fdd9f9b9 | Record as open consumer code, not merged/deployed |
| C2 consumer | Mutable MISER reader is not yet bound to this actual trait | P2 resolved in tracking | evidence / MISER-010 | Name the next binding step and keep task in-progress |
| C3 consumer | Full executor, roster/fetched-report eviction and native/WASM outputs remain | P3 tracked | adoption gates | No full-backend or engine parity acceptance |
| T1 teach | Synthetic matrix is not the real 75-package workload | P3 documented | evidence | Call it 288 boundary fixtures, no production density claim |
| T2 teach | Old &SeasonStats APIs remain while additive migration proceeds | P3 documented | spec | Do not imply source compatibility for a future storage switch |
| T3 teach | Stage progress must distinguish interface from resource outcome | P3 documented | README / pulse11 | Consumer enabler implemented; memory/browser gain remains unproven |
| K1 keeper | Exact consumer revision and independent producer need retention | P3 verified | evidence / public custody | Link fdd9f9b9 and 9af58a5d with local verification locations |
| K2 keeper | Task acceptance includes further adoption evidence | P3 tracked | MISER-010 | Remain in-progress; update latest artifact without erasing EXP004..007 |
| K3 keeper | PR110 remains an independent optimization | P3 documented | evidence | Do not claim either PR merged or a new release published |

Six roles. P1: 0. P2: 2 resolved in evidence/tracking, 0 open. P3: 16
verified/documented/tracked. APPROVED-WITH-CONDITIONS for the adoption tracking.
Top finding: actual core read access is implemented on a review branch, but binding
the mutable backend and measuring complete consumer behavior remain unfinished.

Amendments: preserve independent pre-change oracle provenance; state selected
local/disk-recovery limits; keep explicit actual backend/CI/merge/resource gates.
Root fmt/Clippy/nine tests/checker pass. Adapter code is unchanged in this pulse.
