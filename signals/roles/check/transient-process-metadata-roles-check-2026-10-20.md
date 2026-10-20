---
skill: roles-check
topic: transient-process-metadata
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP021 source/protocol review

Single-agent six-lens review, not independent reviewers. Artifact: EXP021 protocol,
diagnostic-process-metadata.ps1/.mjs, transient_processes.rs. All six roles selected
for process-accounting, identity correctness, consumer boundaries and evidence custody.

| Lens | Finding | Severity | Remedy |
|---|---|---|---|
| layout | OS roles do not split Rust/JS allocations | P3 | No per-thread or causal-resource claim |
| layout | Metadata has producer/output cost | P3 | Separate diagnostic; no saving claim |
| layout | Distinct role maxima need not coincide | P3 | Break down the actual group maximum |
| measure | Added OS work changes timing | P2 resolved | Explicit diagnostic flag and original normal results preserved |
| measure | Original tree selection may overinclude | P2 resolved | Keep every selected byte; report invalid ancestry separately |
| measure | New transients cannot identify old PID57256 | P3 | EXP020 transient remains unknown |
| safety | PID reuse invalidates name/type mapping | P2 resolved | Per-read creation/name vs discovery, parent-birth and root guards |
| safety | Missing/cyclic ancestry cannot qualify | P2 resolved | Rust rejects qualification; count as unknown |
| safety | Command lines may contain private paths | P2 resolved | Serialize only selected PID/name/birth/parent and parsed type flags |
| consumer | Full75/eight/imports/query/restart required | P3 | Same workload actions, post-binding parser validates82 phases |
| consumer | Original sampler/application must survive | P3 | New separate sampler and runner; no consumer source changes |
| consumer | Types do not prove old-worker JS identity | P3 | OS role only; no retrospective engine assignment |
| teach | One sample does not establish lifetime | P3 | Describe observed spans only |
| teach | Filtered totals cannot waive250MiB | P2 resolved | No filtered acceptance total; all bytes conserved |
| teach | Clock rounding/attestation limits | P3 | Explicit1ms tolerance; OS-reported identity, not hostile-clock proof |
| keeper | Clean source before representative runs | P3 | Commit protocol/producer/parser before capture |
| keeper | Negative and missing evidence survive | P3 | Fresh outputs, gzip raw/source/hash custody |
| keeper | Mobile/private hosted gates remain | P3 | No merge/publication/CI retry; MISER-011 stays open |

Roles6; P1:0; P2:6 resolved; P3:12. APPROVED-WITH-CONDITIONS for collection.
Top finding: never replace normal acceptance with filtered diagnostic bytes.
Cross-role consensus: measure/safety/teach require creation guards and all-byte conservation.
Amendments: (1) explicit diagnostic flag and unchanged original sampler;
(2) per-counter creation/name plus complete ancestry validation; (3) serialize only
owned metadata/type flags and preserve every selected memory byte. Forty local tests
and strict Clippy pass. Both full82-phase diagnostics, all40 tests, seven real-capture mutations, source equivalence of original selection/accounting, post-marker/input validation and25 archive custody checks pass. No identity violations observed; new9.7MiB UtilWin processes do not identify the earlier73.72MiB. Original250MiB, Android and private hosted Linux gates remain open. Approve evidence only.
