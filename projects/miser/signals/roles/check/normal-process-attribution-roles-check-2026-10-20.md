---
skill: roles-check
topic: normal-process-attribution
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP020 source/protocol review

Single-agent six-lens review, not independent reviewers. Artifacts: EXP020,
normal-post-binding.mjs, post-binding.mjs and normal_processes.rs.

| Lens | Finding | Severity | Remedy |
|---|---|---|---|
| layout | Renderer labels do not split Rust/JS/thread allocations | P3 | Report shared workbench group; no thread sums |
| layout | Chrome services can hold app-induced resources | P3 | No causal/independent-cost or immutable-floor claim |
| layout | Component peaks are not concurrent | P3 | Break down the actual complete-group peak |
| measure | Attribution can contaminate acceptance | P2 resolved | Sampler exit0/count/monotonic boundary before any added CDP/trace/eval |
| measure | Late PID reuse could mislabel earlier samples | P2 resolved | Creation <=root+previous elapsed-1s; otherwise unknown |
| measure | Post-only tracing bytes must not be added or subtracted | P3 | Annotate only original raw PIDs; every original byte remains |
| safety | Markers can be missing/ambiguous | P2 resolved | Streaming nonce/PID checks plus targetURL/native renderer validation |
| safety | Endpoint clocks can drift | P3 | Reject >100ms endpoint wall/monotonic drift; unobserved clock changes not attested |
| safety | Unknown processes must remain counted | P2 resolved | Byte conservation test and unclassified buckets |
| consumer | Complete normal workload must remain | P3 | Copied original75/eight/905-and332/20/restart actions and82 phases |
| consumer | A new engine marker cannot identify a terminated old worker | P3 | Keep vanished/unbound IDs unknown |
| consumer | No application/launch/default change | P3 | Same9bae39fd artifact; attribution after measurement only |
| teach | Role labels do not waive250MiB | P3 | Keep original whole totals/gates and report scope |
| teach | Smoke result is not normal acceptance | P3 | Separate explicit smoke files/source provenance |
| teach | PID creation qualification is conservative | P3 | First samples unknown; no hostile clock/manipulation guarantee |
| keeper | Raw source and negative outcomes must survive | P3 | Fresh paths; preserve optional target failures and raw post trace |
| keeper | No falsely completed normal prefix if attribution fails | P3 | Keep normal completed separate from attribution_failed |
| keeper | Open mobile/hosted gates remain | P3 | No new CI retry or publication; six single-agent lenses |

Roles6; P1:0; P2:4 resolved; P3:14. APPROVED-WITH-CONDITIONS for evidence collection.
Top finding: late attribution must never contaminate or narrow normal whole totals.
Cross-role consensus: measure/safety/keeper require boundaries and unknown-byte conservation.
Amendments: (1) terminal sampler/count/monotonic boundary;
(2) nonce/target/type/creation guards; (3) all-byte role sums at concurrent group peak.
All33 local all-target tests, strictClippy, formatting and checker pass. Isolated
smoke verifies marker capability only. Two full normal captures validate82 phases, all inputs/source identities, boundaries,
all raw maxima, marker/type/target/birth guards and role byte conservation.30 exact
archives retained. Peaks428.08/387.61MiB still fail250MiB; an unidentified73.72MiB
single-sample PID stays counted, and no immutable-floor/causal resource claim is made.
Approve evidence scope only. Transient process metadata remains next; Android/
private-hosted gates remain open.

Final parser adds checked byte arithmetic and cross-run source/input/order checks;
a replay preserves every existing numeric role output. Raw captures remain unchanged.
