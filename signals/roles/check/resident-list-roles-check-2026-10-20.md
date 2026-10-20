---
skill: roles-check
topic: resident-list
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---
# EXP013 rejected-trial evidence review

Single-agent lenses. Scope: faithful experiment, rejection and restoration evidence;
not release approval. Reviewed protocolb63dcd1, candidateff77c214, runner477e7675,
restoration023138e8, all four raw normal reports/traces, artifact inventories,
functional successes/failures, standard build and hosted trial run39488159830.

| Role | Finding | Severity/disposition | Evidence/remedy |
|---|---|---|---|
| layout | Fewer row allocations need not reduce process peak | P2 resolved | DOM60/60→0/0 retained separately from mixed process results |
| layout | New row map adds ownership/state complexity | P3 verified | Bounded by current revisions; rejected main restored |
| layout | Engine/input changes would invalidate attribution | P3 verified | Onlymain/provenance/shell differ in both candidate variants |
| measure | First pair regresses15.11MiB; reverse improves13.04MiB | P2 resolved | Primary repeated10MiB criterion explicitly fails |
| measure | Baseline/cadence noise prevents a universal causal claim | P3 explicit | Blank deltas and median/max sample gaps retained |
| measure | Working-set direction cannot replace private criterion | P3 explicit | Separate raw metrics; all original250MiB checks fail |
| safety | Per-row closures and delegated lookup have different lifetimes | P3 bounded | Functional held-button observation, no persistent leak claim |
| safety | Reuse could break order, current selection or eviction | P3 verified | Both backends pass nine-load/order/export/unload/reload checks |
| safety | Restoration must reproduce previous application bytes | P2 resolved | Original main.js/WASM exact equality plus fresh standard build/checks |
| consumer | DOM churn alone does not meet the requested memory outcome | P2 resolved | UI trial rejected and reverted; no default adoption |
| consumer | Offline/persistence/export behavior must survive | P3 verified | Candidate/restored browser suites and two-parser PDFs pass |
| consumer | Startup fails before the package loop | P3 follow-up |277.70–281.84MiB; startup attribution prioritized |
| teach | Observed166.78ms exceeds100ms but not governing500ms | P3 explicit | Raw sample retained; no threshold revision |
| teach | Failed probes must not be blamed on product changes | P3 resolved | Both caught on original control; corrected readiness/nested-summary handling |
| teach | Binary reuse differs from an actual new Rust build | P3 explicit | Candidate isolation disclosed; actual restored product build separately passes |
| keeper | Negative candidate source and raw samples must remain | P3 verified | Historical commits and66 exact raw/source archives in custody |
| keeper | Hosted trial green is not current restored-source CI | P3 explicit | Source477e7675 named; restored application paths match earlierda22174c |
| keeper | Full acceptance/task status cannot advance to done | P3 retained | MISER-011 in progress;250MiB/Android/private billing gates remain |

Three amendments: reject/revert the trial after the declared criterion fails;
retain both pair directions plus warm/cadence/provenance differences; validate
restoration and distinguish trial CI from final source. Four P2 findings resolved
for experiment/report scope. No P1 in that scope; whole-browser/mobile acceptance
remains open. No hidden-UI, GC, baseline or launch-setting waiver.
