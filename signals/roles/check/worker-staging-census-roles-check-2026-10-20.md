---
skill: roles-check
topic: worker-staging-census
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP019 source/protocol review

Single-agent six-lens review, not independent reviewers. Artifacts: EXP019,
worker-buffers.mjs and worker_buffers.rs. Diagnostic source only; no adoption.

| Lens | Finding | Severity | Remedy |
|---|---|---|---|
| layout | Staging input and main recovery bytes serve different owners | P3 | Preserve borrowed-input/last-good semantics; census only |
| layout | First8 staging volume is only5.2043MiB | P3 | Do not infer a10MiB OS saving from deleting one copy |
| layout | Cumulative bytes are not retained memory | P2 resolved | Separate totals, not-collected cohort and OS metrics |
| measure | Worker priming changes deferred startup and timing | P2 resolved | Explicit diagnostic exception; all83 phases counted; no normal acceptance |
| measure | WeakRefs do not establish live strong ownership | P2 resolved | Record observable cohort only; single dereference/job caveat |
| measure | Repeated outcomes and lost records required | P3 | Two fresh complete runs, max1000/reject drops |
| safety | Observer must not retain payload bytes | P2 resolved | Store metadata/WeakRefs only; no arrays/views/closures over payload |
| safety | Request identity drift could fake shrinking cohorts | P3 | Rust rejects changed prefixes, duplicate/nonmonotonic IDs and resurrection |
| safety | Termination is not a measured zero | P2 resolved | Old worker close yields metrics_unavailable; guard test |
| consumer | Preserve75/eight/905-and332/20/restart workload | P3 | Copied producer assertions and Rust independent sizes/order |
| consumer | Source staging behavior could drift | P3 | Main staging expression guard and compiled main/worker hashes |
| consumer | No candidate API/default change | P3 | All edits private diagnostic code; consumer application untouched |
| teach | 10MiB is an investigation lead only | P3 | After75 in both runs; not adoption or budget waiver |
| teach | Natural collection differs from forced collection | P3 | No explicit GC or heap snapshot; no leak proof |
| teach | Normal control results remain authoritative | P3 | EXP018 failures retained; separate diagnostic peaks |
| keeper | Raw observations and source must survive | P3 | Exact report/samples/source gzip custody with fresh paths |
| keeper | Sample coverage must include priming | P3 | 83 unique phase identities; missing/duplicate names rejected |
| keeper | Open gates and scoped review stay explicit | P3 | Single-agent six lenses;250MiB/mobile/Linux remain open |

Roles6; P1:0; P2:5 resolved; P3:13. APPROVED-WITH-CONDITIONS.
Top finding: priming/Worker.evaluate deliberately change lifecycle; no normal peak inference.
Cross-role consensus: layout/measure/teach reject cumulative/weak-to-RSS equivalence.
Amendments: (1) explicit priming phase included in every OS metric;
(2) metadata/WeakRefs only, with unavailable termination state;
(3) independent catalog/request/cohort/phase guards and negative tests.
All26 local all-target tests, strictClippy, formatting and repository check pass.
Two real captures validate77 input identities/sizes and all83 phases, no drops.
Both show zero catalog input cohort at75, so the predeclared10MiB investigation
condition fails; preserve handoff/recovery/borrowed semantics.18 exact custody
archives, source hashes, OS recomputation/root/clock checks pass. Old-worker close
remains unavailable, not zero. Only load payloads are covered; compressed archive/
expansion/native/main backup storage is excluded. Approve evidence scope only;
no leak-free, causal GC, normal250MiB, Android or private-hosted claim. Next process
cost mapping must keep attribution instrumentation outside normal sample intervals.
