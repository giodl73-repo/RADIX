---
skill: roles-check
topic: buffer-census
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP017 source/protocol review

Single-agent six-lens review; not independent reviewers. Evidence scope only.
Artifact: EXP017, buffers.mjs and buffer_census.rs.

| Lens | Finding | Severity | Remedy / evidence |
|---|---|---|---|
| layout | Cumulative copy bytes are not retained ownership | P2 resolved | Keep cumulative and not-collected counters distinct |
| layout | Main backup/staging/WASM copies have different jobs | P3 | Source audit retains recovery and isolated input semantics |
| layout | No whole-browser gain measured | P3 | Only select a future trial from this census |
| measure | WeakRefs cannot certify liveness or leak | P2 resolved | Report not-collected observations, with job lifetime caveat |
| measure | Observer omits worker and native snapshots | P3 | Explicit main-context scope |
| measure | Two complete fresh processes required | P3 | Preserve counts/OS data/failures in fresh paths |
| safety | Unexpected source drift could invalidate clone interpretation | P2 resolved | Require exact explicit clone expression and archive source hash |
| safety | Dropped entries or corrupt byte totals could pass | P2 resolved | Bound1000; Rust validates independent catalog totals and rejects drops |
| safety | No GC or product modifications | P3 | Digest wrapper forwards original this/arguments and native promise |
| consumer | Complete workload must remain | P3 | Copied75/eight/905/332/20/restart assertions retained |
| consumer | Catalog metadata already uses digest index | P3 | Do not claim full JSON parsing in known main-context loads |
| consumer | Hash snapshot safety matters for any future candidate | P3 | Require offset/shared/mutation/transfer tests before production change |
| teach | 10MiB is a lead threshold, not budget waiver | P3 | Predeclared falsification and separate250MiB gate |
| teach | WebCrypto also copies input | P3 | PrimaryW3C source cited; native copy remains unmeasured |
| teach | Observer itself allocates metadata | P3 | Label overhead; no normal acceptance inference |
| keeper | Source/raw provenance required | P3 | Archive adapter, consumer source, reports/samples and hashes |
| keeper | Do not overwrite older failures | P3 | New EXP017 output paths only |
| keeper | Mobile/hosted/resource gates remain open | P3 | MISER-011 stays in-progress |

Roles reviewed6; P1:0; P2:4 resolved; P3:14. APPROVED-WITH-CONDITIONS.
Top finding: uncollected bytes are not exact live ownership or an OS saving.
Cross-role consensus: layout/measure/teach reject cumulative-to-RSS equivalence.
Amendments: (1) weak observation naming/scope; (2) source-shape/hash guard;
(3) independent catalog totals and drop/coverage negative checks.
Local22 all-target tests, strictClippy, formatting and repository checker pass.
Both complete measured captures pass independent catalog calls/bytes/coverage checks;
source hashes agree, zero records dropped. All12 exact raw/source archives retained.
Predeclared10MiB lead condition met;22 tests/strictClippy/checker pass. Weak-cohort
observations support temporary churn, not a leak or exact liveness claim. Candidate
view-based digest still requires offset/shared/mutation/transfer and full normal
ABBA comparison before any saving/adoption claim. Original250MiB/mobile/Linux
requirements remain unmet. Evidence approval only.
