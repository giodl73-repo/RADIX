# MISER tracker

Generated from `tracker.json` by `cargo run -- tracker --write .`.
Statuses describe deliverables; they do not certify experimental claims.

## MISER-001: Foundation and review guidance

Status: **done**. Reviewer: [.roles/stakeholders/keeper.md](.roles/stakeholders/keeper.md).

Artifact: [README.md](README.md).

Acceptance: Rust checks, six review lenses, doctrine, reviewed tracker, and clean published private repository.

## MISER-002: Synthetic sparse-payload experiment

Status: **done**. Reviewer: [.roles/parliament/measure.md](.roles/parliament/measure.md).

Artifact: [evidence/README.md](evidence/README.md).

Acceptance: Field-level parity, requested-byte instrumentation, isolated repeated sparse/dense/empty runs, and honest evidence interpretation.

## MISER-003: IceLines full-crate inventory and corpus adapter

Status: **in-progress**. Reviewer: [.roles/parliament/layout.md](.roles/parliament/layout.md).

Artifact: [evidence/EXP-002.md](evidence/EXP-002.md).

Acceptance: Pinned sources/corpus; layout, ownership, capacity, cardinality and native allocation baseline across the crate.

## MISER-004: IceLines native and WASM adoption

Status: **in-progress**. Reviewer: [.roles/stakeholders/consumer.md](.roles/stakeholders/consumer.md).

Artifact: [evidence/EXP-011.md](evidence/EXP-011.md).

Acceptance: Real end-to-end gain with unchanged workload; semantic/API/serialization parity, separate browser metrics, and reversible migration.

## MISER-005: Second consumer and reusable guidance

Status: **planned**. Reviewer: [.roles/editorial/teach.md](.roles/editorial/teach.md).

Artifact: [design/PRINCIPLES.md](design/PRINCIPLES.md).

Acceptance: Reproduce or refute an experiment in another Rust consumer; publish bounded guidance including density and regressions.

## MISER-006: FERRIS and portfolio integration

Status: **planned**. Reviewer: [.roles/stakeholders/keeper.md](.roles/stakeholders/keeper.md).

Artifact: [README.md](README.md).

Acceptance: Explicit adapter and portfolio registration using existing conventions, without coupling the lab to a build platform.

## MISER-007: Portable WASM learning explorer

Status: **planned**. Reviewer: [.roles/stakeholders/consumer.md](.roles/stakeholders/consumer.md).

Artifact: [CONTEXT.md](CONTEXT.md).

Acceptance: Owner-approved access boundary; same Rust core in a useful browser explorer, separate modeled/native measurements, reproducible WASM build and browser evidence.

## MISER-008: Clear account billing blocker and verify hosted Linux CI

Status: **blocked**. Reviewer: [.roles/stakeholders/keeper.md](.roles/stakeholders/keeper.md).

Artifact: [evidence/PUBLICATION.md](evidence/PUBLICATION.md).

Acceptance: Account permits GitHub Actions jobs; run current-main CI and retain actual Linux test, parity, checker, and release-smoke results.

## MISER-009: Measure right-sized finalized stint vectors

Status: **done**. Reviewer: [.roles/parliament/layout.md](.roles/parliament/layout.md).

Artifact: [evidence/EXP-003.md](evidence/EXP-003.md).

Acceptance: Direct baseline/candidate construction on pinned real corpus; full row/serialization parity; allocation, load/query and conversion-peak tradeoffs; no cloned-baseline capacity loss.

## MISER-010: Prototype typed hot rows and sparse report stores

Status: **in-progress**. Reviewer: [.roles/parliament/layout.md](.roles/parliament/layout.md).

Artifact: [evidence/EXP-010.md](evidence/EXP-010.md).

Acceptance: Preserve payload widths/missingness and equivalent lookup/index functionality; include rich report densities and borrowed-view seam costs; native/WASM parity before adoption.

## MISER-011: Deferred: remaining browser memory attribution

Status: **planned**. Reviewer: [.roles/parliament/measure.md](.roles/parliament/measure.md).

Artifact: [evidence/EXP-036.md](evidence/EXP-036.md).

Acceptance: Separate GPU/compositor, renderer/UI/JS, worker backing-store and allocator high-water costs under unchanged launch and75-package workload; preserve functionality and fixed250MiB gate; retain repeated raw positive/negative outcomes before any default adoption. Parked by owner after EXP036; resume only for a concrete product decision, not another observer-only experiment.

## MISER-012: Prototype cold resident repositories from measured owner split

Status: **in-progress**. Reviewer: [.roles/parliament/layout.md](.roles/parliament/layout.md).

Artifact: [evidence/EXP-026.md](evidence/EXP-026.md).

Acceptance: Exact actual-engine owner split and full pre-release parity; then reversible inactive-repository rebuild prototype preserving8 keys/LRU/input budget, full API/detail/export and failed-selection rollback, with native/WASM retained/load-peak/latency and unchanged whole-browser250MiB evidence before adoption.

## MISER-013: Diagnose completed browser query timing boundaries

Status: **done**. Reviewer: [.roles/parliament/measure.md](.roles/parliament/measure.md).

Artifact: [evidence/EXP-027.md](evidence/EXP-027.md).

Acceptance: Two fresh full-workload diagnostic runs with correlated submit/post/reply/DOM stamps, Rust validation and raw evidence; bounded next investigation, retaining original 250MiB/500ms failures.

## MISER-014: Measure native inline versus boxed stats map values

Status: **done**. Reviewer: [.roles/parliament/layout.md](.roles/parliament/layout.md).

Artifact: [evidence/EXP-037.md](evidence/EXP-037.md).

Acceptance: Four actual-engine ABBA samples, complete resident/query/detail/export parity, retained/peak/calls/time tradeoffs and review preserved. Native21.34%/10.58% retained reduction qualifies adoption review only; setup budget overrun and failures retained. No WASM/browser/default adoption claim.

## MISER-015: Review opt-in native boxed stats adoption

Status: **in-progress**. Reviewer: [.roles/stakeholders/consumer.md](.roles/stakeholders/consumer.md).

Artifact: [evidence/NATIVE-BOXED-ADOPTION.md](evidence/NATIVE-BOXED-ADOPTION.md).

Acceptance: Concrete default-off ICELINES proposal with rich-row mutation/eviction coverage and both native feature configurations checked. Finish EXP038 actual native loader/career occupancy and query timing with complete parity, requested/process memory, all raw outcomes and an explicit adoption decision. WASM/browser work stays parked; no default activation is implied.

