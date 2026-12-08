---
skill: roles-check
topic: full-allocator-lifetimes
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP016 source/protocol review

Single-agent review through six installed lenses, not independent reviewers.
Artifact: EXP016 protocol, full-workload adapter and Rust coverage/provider reader.
Evidence collection is authorized in scope; measured conclusions are scoped to the two completed diagnostics, with both earlier failures retained.

| Lens | Finding | Severity | Reference / remedy |
|---|---|---|---|
| layout | Provider roots overlap; a reconstructed sum would mislead | P2 resolved | allocators.rs retains roots separately; no sum |
| layout | Supplemental global blocks could be mistaken for duplicate process roots | P2 resolved | Separate all-global blocks; reject duplicate process blocks; retain cc descendants and full graphs |
| layout | Native retained gains do not explain browser peak | P3 | EXP016 explicitly descriptive; preserve separate native/WASM results |
| measure | Startup-only dumps cannot represent75-package lifetimes | P2 resolved | full-workload.mjs copies all normal package/import/query/restart actions |
| measure | Extra dumps/waits change timing and memory | P3 | Protocol excludes instrumented data from250MiB acceptance |
| measure | Dump failure could be silently bypassed | P2 resolved | Two initial failures retained; strict validator still rejects false responses, explicit partial mode omits values |
| safety | Missing/swapped checkpoints could yield plausible output | P2 resolved | Explicit FULL_PHASES order and negative tests |
| safety | Counts/residency/imports cannot be inferred from completion flag | P2 resolved | Rust rejects incomplete counts, duplicateIDs, >8 residents and wrong905/332 imports |
| safety | Integer/identity/unit boundaries remain strict | P3 | Existing GUID remap/ambiguity and byte-unit tests retained; no unsafe change |
| consumer | Keep full normal actions and complete result checks | P3 | Copied queryCommitted includes total count, summary, mounted44 bound, inert release |
| consumer | Extra startup idle/detail are not normal actions | P3 | Full mode excludes EXP015-only idle/detail, documents differences |
| consumer | No product change or default adoption | P3 | All edits in private MISER; PR113 remains opt-in |
| teach | Plateau would refute monotonic compositor speculation | P3 | Protocol states explicit falsification condition |
| teach | Legacy evidence must remain interpretable | P3 | Exact byte-identical EXP014/015 analyzer replays passed |
| teach | Reported bytes are provider accounting, not physical RAM | P3 | No root summation or OSprivate equivalence |
| keeper | Source of copied actions may drift | P3 | Record consumer source SHA256 and preserve source bytes with custody |
| keeper | Sampler timeout is not permission to restart blindly | P3 | Keep180s limit and fresh paths; poll live handles to terminal |
| keeper | Mobile/normal/hosted gates remain open | P3 | MISER-011 stays in progress; no CI retry or publication |

Roles reviewed:6. P1:0; P2:6 resolved; P3:12.
Verdict: APPROVED-WITH-CONDITIONS for diagnostic evidence only; no adoption/resource acceptance.
Top finding: full actions and checkpoint coverage must precede interpretation.
Cross-role consensus: measurement/consumer reject substituting diagnostics for normal acceptance.

Amendments applied:
1. Copy the complete consumer workload with result/residency assertions and source hash.
2. Add exact checkpoint/count/residency/import guards and two negative-test groups.
3. Retain compositor descendants only in full-mode output; legacy byte replays stay identical.

Local checks:20 all-target tests, strictClippy, formatting, repository check anddiff-check pass.
Two complete real captures pass no-loss/identity/count/dump checks. Initial two failures and all32 raw/source/guard archives remain; EXP014/015 replay byte equality passes.

Final amendments add explicit failure/GC guards and a separate-global namespace rule
with duplicate-process rejection. A synthetic response corruption proves strict
rejection, data_sufficient:false and omission of failed-phase provider values.
Compositor monotonic growth is refuted at sampled checkpoints; loading/eviction
native-allocation lifetimes remain unproven. No new optimization, normal250MiB
acceptance, Android evidence or private hosted Linux pass is claimed.
