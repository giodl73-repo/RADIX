---
skill: roles-check
topic: digest-view-trial
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP018 trial review

Single-agent six-lens review of protocol, candidate helper/tests and semantic probe.

| Lens | Finding | Severity | Remedy |
|---|---|---|---|
| layout | Native WebCrypto snapshot still exists | P3 | Do not claim zero-copy hashing or native allocation removal |
| layout | Regular inputs need exact bounds | P2 resolved | Explicit byteOffset/byteLength view; Node tests verify pointer and hash |
| layout | Shared/resizable subclass iteration must not replace stored bytes | P2 resolved | Final constructor-copy fallback for shared/resizable buffers plus regression tests |
| measure | Cumulative reduction is not a peak saving | P2 resolved | Full normal ABBA and repeated10MiB criterion |
| measure | Artifacts must be comparable | P3 | Clean standard builds; same WASM/data/styles except build metadata/digest module |
| measure | No diagnostic interventions in controls | P3 | Use original memory.mjs with fresh processes/all82 phases |
| safety | Snapshot can break if mutation/transfer races change meaning | P2 resolved | Node and actual-browser tests required before controls |
| safety | Overridden getters and resizable OOB views changed input semantics | P2 resolved | Intrinsic getters/at validation plus subclass/RAB regression tests |
| safety | Input buffer must stay attached | P3 | No transfer/detachment in digest itself |
| consumer | Recovery and acquisition checks remain | P3 | Focused offline/catalog/resident/export checks on candidate |
| consumer | No default sparse-store adoption | P3 | Candidate remains unpublished; no merge |
| consumer | Invalid refresh must preserve previous owner | P3 | No staging/Rust owner code changes |
| teach | Allocation removal is a component claim | P3 | Label separate from RSS/browser peak |
| teach | Shared behavior is not coherent atomic snapshot | P3 | Preserve prior copy semantics; no stronger claim |
| teach | Rejection remains useful evidence | P3 | Revert app if predeclared normal criterion fails |
| keeper | Source and raw outcome custody required | P3 | Clean revisions/new output paths; archive failures |
| keeper | Mobile/hosted gates remain separate | P3 | No waived250MiB or new CI retry |
| keeper | Scoped review is not independent verification | P3 | Six single-agent lenses; actual tests remain required |

Roles6; P1:0; P2:5 resolved by revised source/tests/protocol; P3:13.
APPROVED-WITH-CONDITIONS for trial, not adoption.
Top finding: no normal peak saving inferred from fewer JS copies.
Cross-role consensus: layout/measure/teach require distinct allocation/OS scopes.
Amendments: (1) exact bounded view/shared fallback; (2) snapshot/transfer/error tests;
(3) explicit repeated10MiB normal ABBA criterion with reversal on failure.
Initial170 tests missed two demonstrated subclass regressions; revised172 tests/typecheck pass and fresh revised artifact is built. Revised actual-browser
semantics/functional checks and four normal controls remain pending.

RevisionB actual-browser failure: valid resizable inputs need fixed copy too.
RevisionC adds intrinsic resizable getter/fallback and resize-after-call checks;
all initial mismatches and failed browser report remain retained. No B normal run.


Final evidence review: C passes173 Node tests/typecheck, ten actual Chromium cases
and offline/catalog/persisted/resident suites. All four final normal82-phase runs
complete, but private peaks391.12/393.00/420.58/383.19MiB fail the repeated10MiB
criterion. Reject application adoption. Reverted9bae39fd restores exact control
application bytes;172 retained semantic units, ten restored browser cases and four
focused suites pass. Failed initial subclass/RAB outcomes and two initial normal
runs stay separate from final ABBA. No causal GC/general regression inference.
Approve negative evidence/test/guidance scope only; original250MiB, Android and
private hosted Linux requirements remain unmet. No merge or publication.
