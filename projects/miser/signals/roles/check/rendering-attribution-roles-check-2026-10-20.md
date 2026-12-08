---
skill: roles-check
topic: rendering-attribution
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---
# EXP012 diagnostic evidence review

Single-agent lenses, not independent reviewers. Evidence: protocol/spec, producer
bac77d67, exp012-summary/custody, both raw reports/traces, initial analyzer failure,
final analyzer source and unchanged EXP011 artifact identities. Review approves
faithful diagnostic reporting, not the resource gate or an optimized product.

| Role | Finding | Severity/disposition | Evidence/remedy |
|---|---|---|---|
| layout | Process totals cannot identify struct or CSS allocation ownership | P2 resolved | Report rejects those causal claims |
| layout | DOM retention differs from native/layout cache retention | P3 documented | Hide sets only root display; heap/native counts stay distinct |
| layout | Component savings cannot certify whole-browser gains | P3 retained |250MiB gate and EXP011 controls remain |
| measure | Short stages contain only3–6 samples | P2 resolved for reporting | Five-sample qualification false; no supported positive estimate |
| measure | First analyzer failure must survive revision | P2 resolved | Initial code/error gzip archives and custody hashes retained |
| measure | Mixed cycles cannot be summarized as a repeatable release | P2 resolved | All four GPU/renderer cycle results retained; claim_supported:false |
| safety | Intervention must restore exact style and state | P3 verified | Both reports restored:true; style/context/result-count invariants |
| safety | GC and rendering interventions cannot be conflated | P3 verified | Mutually exclusive flags; neither run forces GC |
| safety | Diagnostics must not enter normal target classification | P2 resolved | Prefix cutoff excludes all diagnostic stages and subsequent restart |
| consumer | Hidden UI is not an acceptable optimized product | P3 explicit | Diagnostic-only helper; no product artifact changes |
| consumer | Workload may not be reduced to make the test pass | P3 verified | Both75-package/eight-window/two-import/20-query runs complete |
| consumer | Suspected resident-list buffer retention needs proof | P3 follow-up | Hypothesis only; inspect retained paths and unchanged controls next |
| teach | Timing/allocator/collection confound interpretation | P3 documented | Report describes natural heap-capacity drops and coarse gaps |
| teach | Reproduction needs exact producer plus analyzer bytes | P3 resolved |13 raw/source gzip archives and extraction/invocation instructions |
| teach | Private bytes differ from RAM and JS heap capacity | P3 explicit | OS/CDP boundaries and nonsimultaneous snapshots retained |
| keeper | Protocol edits must remain visible | P3 verified | Initial/clarification commits retained; no rewritten history |
| keeper | Task status cannot be done after a failed budget | P3 verified | MISER-011 remains in progress |
| keeper | Physical phone and Linux billing remain external gates | P3 retained | No Android/hosted-private acceptance claim |

Three amendments: preserve short-stage qualification and initial analysis failure;
retain every cycle with no CSS-specific or hidden-product saving claim; keep
normal-prefix/resource/Android boundaries explicit. All five P2 findings resolved
for evidence scope. No P1; deeper sampling and a real usable optimization remain
required before any performance/adoption claim. Local lab checks run after updates.
