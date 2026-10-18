---
skill: roles-check
topic: icelines-mutable-read
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP-007 common mutable-read API review

Scope: private adapter facade and mutated cached-data projections. Reviewed shared
access/lifecycle/bridge diff, spec, 15 raw samples, custody, pulse, design and tracker.
One agent applies six repository lenses; no independent reviewers or production
consumer parity is claimed.

Selected: layout for enum/scratch growth; measure for zero-allocation and query
scopes; safety for lifetimes and stale keys; consumer for actual APIs; teach for
input/comparison boundaries; keeper for provenance and next migration work.

| ID / role | Finding | Severity / state | Reference | Remedy / remaining condition |
|---|---|---|---|---|
| L1 layout | Adding the mutable variant increases the common native handle | P2 resolved | raw sizes / evidence | Publish 24 versus prior two-backend 16; new scratch 308,376; do not reuse old 85.71% claim |
| L2 layout | Direct references remain smaller than the lazy common facade | P3 retained | three-way measurement | State lazy scratch is three times direct; choose actual consumer facade shape deliberately |
| L3 layout | Mutated actual-cache allocation denominator differs from prior cases | P3 documented | construction/churn scope | Do not compare 64.80% to EXP-006's synthetic repeated-sweep 30.85% as incremental improvement |
| M1 measure | Zero retained bytes alone would hide transient borrow allocations | P2 resolved | borrowed_walk / validate | Require zero retained/peak/cumulative bytes AND allocation calls in every measured reference walk |
| M2 measure | Query scratch is not allocation-free borrowing or process memory | P3 documented | separate scopes / tables | Separate the scalar-returning walk from allocating sort/vector queries and RSS/WASM/browser |
| M3 measure | Forward/reverse triplets keep eager in the middle | P3 retained | run order / timings | Retain all samples and ranges; no general speed or fully counterbalanced-design claim |
| S1 safety | Payload/row relocation could break borrowed reads despite eager parity | P2 resolved | six states / lifecycle parity | Compare full fields/JSON/keyed borrows after relocation/removal/eviction/restoration, check removed keys absent |
| S2 safety | A temporary lookup key must not shorten the returned owner borrow | P2 resolved | Mutable::borrow / lifetime test | Store-bound return lifetime; unit fixture drops temporary key before using handle |
| S3 safety | A checksum alone does not establish full-value correctness | P2 resolved | check / preflight | Exact typed/JSON and ordered projections precede timing; full final snapshot matches original cached source |
| C1 consumer | Common RowRef is still only a private adapter API | P3 adoption gate | pub(super) / scope | Move to an additive actual IceLines read surface before claiming catalog/executor support |
| C2 consumer | Existing &SeasonStats public interfaces cannot simply change type | P3 adoption gate | migration design | Preserve old APIs during additive read migration; select versioned backend transition later |
| C3 consumer | Actual repository indexes/LRU and native/WASM output behavior remain absent | P3 adoption gate | omitted owners / MISER-010 | Test real rosters/fetched reports, queries, exports/revisions and browser resource separately |
| T1 teach | Broadened internal visibility could be mistaken for a public release | P3 documented | shared facade / evidence | State module-only visibility, no consumer API/backend or publication change |
| T2 teach | Cached reports have missing/duplicate and season-provenance limits | P2 resolved | data section | Retain 910/895/873 matches, last-row-wins, TOI season check and weaker realtime context |
| T3 teach | Private projections do not replace 108 catalog stat reads | P3 documented | shared query function / next gate | Do not fork stat formulas into MISER; validate real consumer implementation next |
| K1 keeper | Old reports refer to earlier handle layouts and source revisions | P3 retained | immutable exp005/006 reports | Keep originals unchanged; each new measurement records clean revision and its observed layout |
| K2 keeper | Common-read wiring advances but does not finish MISER-010 | P3 tracked | tracker / pulse10 | Keep in-progress, update artifact, explicitly move next work to actual consumer read facade |
| K3 keeper | Commands need matching cached inputs and raw provenance | P3 documented | README / custody | Keep input hashes/commands and code/lock/binary hashes; no consumer data redistribution |

Six roles; P1: 0. P2: 6 resolved, 0 open. P3: 12 documented, retained or
tracked. Verdict APPROVED-WITH-CONDITIONS for the native private integration.
Top finding: mutable borrowed reads now work without owned-row caching, but the
three-backend handle grows and actual consumer migration is unproven. Safety and
consumer agree private field parity is necessary, not real catalog/executor parity.
Layout and measure agree the direct-reference baseline and increased scratch must
remain visible.

Three amendments incorporated:
1. Keep all typed accessors and projection functions shared across backends, with
   exact mutation-state and owner/lifetime verification.
2. Require zero peak/cumulative/call counters for the reference walk and publish
   the actual new 24-byte handle and direct/eager/lazy scratch comparison.
3. Keep old measurements immutable and name the additive actual-consumer read API,
   catalog/query and native/WASM/backend gates explicitly.

Validation: nine root and nineteen adapter tests, both fmt/Clippy, strict new and
prior report validators and repository/tracker checks. No hosted private-CI,
actual engine/backend, whole-browser criterion or physical Android acceptance.
