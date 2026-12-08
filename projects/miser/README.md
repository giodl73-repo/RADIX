# MISER

**Be MISER-ly on space.** A Rust lab for learning and proving efficient data
representations, with IceLines as the first planned real consumer.

The unit of progress is a reproducible experiment with preserved semantics and
measured tradeoffs. Guidance follows evidence. A smaller struct is a hypothesis;
a smaller complete workload is the consumer result we ultimately want.

Current priority: [bounded Rust structure trials](context/waves/2026-10-22-rust-structures/WAVE.md). Browser-observer research is parked; the250MiB browser target remains unmet.

## Run the lab

Requires Rust 1.95.0 and git. Run from this repository root:

```powershell
cargo test --all-targets --locked
cargo run --locked -- check .
cargo run --release --locked -- bench 20000 42 20 10 5 target/sparse-run.json
cargo run --release --locked -- validate-report target/sparse-run.json
```

Benchmark arguments: rows, seed, goalie-every-N (0 disables), report-every-N,
repetitions, new output path. Try `0 0`, `20 10`, and `1 1` for the occupancy
arguments. Each sample is a fresh child process; variants alternate order.
The output includes raw allocations, byte peaks, construction/query timing,
source/toolchain/platform, and a semantic digest. Output paths are never overwritten.
Commit code before recording representative evidence to capture a clean source revision.

EXP-001 compares inline optional payloads with compact rows and sparse payload vectors.
It is synthetic native allocation evidence. It does not measure IceLines, WASM linear
memory, or whole-browser memory. See [measurement boundaries](docs/MEASUREMENT.md).

## Work and review

- [Tracker](TRACKER.md), generated from [typed task data](tracker.json), and [GitHub issues](docs/GITHUB-ISSUES.md).
- [Review panel](.roles/ROLE.md): layout, measurement, safety, consumer, learning, maintenance.
- [Doctrine](.pitfall/PITFALL.md): principles, invariants, and reusable mistakes.
- [IceLines study](docs/ICELINES-STUDY.md): whole-crate inventory and adoption gates.
- [Pinned IceLines adapter](adapters/icelines/README.md): real-corpus layout and native allocation inventory, separate from the default lab build.
- [Experiment specs](experiments/): planned and executable hypotheses.
- [Evidence](evidence/README.md): raw reports and bounded interpretations.
- [Product plan](PRODUCT_PLAN.md), [operating context](CONTEXT.md), and [review](signals/roles/check/miser-foundation-roles-check-2026-10-17.md).

`cargo run -- tracker --write .` regenerates the tracker. `miser check .` validates
strict JSON schemas, IDs, artifact references, and tracker drift. It does not certify
scientific validity, review quality, or that a task marked done truly meets its acceptance.
Reviewers must inspect that evidence. Reports are checked by `validate-report` separately.

## Relationship to the portfolio

MISER owns space-efficiency experiments and executable checks. ROLES supplies the review
convention; PITFALL supplies the doctrine pattern; STACK-AND-TRACK informs predicted versus
measured impact. MAXIM may receive proven educational guidance. FERRIS integration and
real consumer adoption remain tracked future work. MISER is not a replacement build system.

Primary technical reading: the [Rust Performance Book on heap allocations](https://nnethercote.github.io/perf-book/heap-allocations.html)
and [type sizes](https://nnethercote.github.io/perf-book/type-sizes.html). These motivate
experiments; local measurements determine conclusions.

MIT licensed. Initial repository visibility is private. No credentials or consumer datasets belong here.

Publication status: [local verification and completed hosted Linux validation](evidence/PUBLICATION.md).

Real IceLines baseline: [EXP-002 results](evidence/EXP-002.md), [next storage designs](docs/research/2026-10-17-optimized-storage-design.md), and [six-role review](signals/roles/check/icelines-real-inventory-roles-check-2026-10-17.md).

First real-data candidate: [EXP-003 stint-vector results](evidence/EXP-003.md) measure native normalized-repository savings with full normalized parity; production/WASM adoption is still pending.

[EXP-003 six-role review](signals/roles/check/icelines-stint-capacity-roles-check-2026-10-17.md) approves the native experiment evidence; adoption remains a separate gate.

Actual integration: [native/WASM/browser results](evidence/EXP-003-INTEGRATION.md) and [consumer PR #110](https://github.com/giodl73-repo/ICELINES/pull/110). The private-byte browser criterion remains unmet.

Typed sparse rows: [EXP-004 native prototype](evidence/EXP-004.md) measures real-base savings, dense regression and conversion costs; consumer adoption remains pending.

Borrowed access: [EXP-005](evidence/EXP-005.md) measures lazy query scratch, direct-reference overhead and partial actual cached reports; [API migration design](docs/research/2026-10-17-borrowed-storage-seam.md) keeps adoption gates explicit.

Mutable lifecycle: [EXP-006](evidence/EXP-006.md) measures refresh/removal/window eviction, owner back-references, bounded repeated sweeps and exact post-drop requested-byte release; consumer integration remains pending.

Connected mutable reads: [EXP-007](evidence/EXP-007.md) reuses the lazy API over owner tables, checks actual-cache mutation states, and records zero-allocation reference traversal plus three-backend handle growth.

Actual consumer read API: [IceLines PR #111 and independent catalog parity](evidence/ICELINES-READ-FACADE.md); sparse backend adoption is still in progress.

Actual mutable catalog binding: [EXP-008](evidence/EXP-008.md) passes the real core catalog, sorting and boolean filters across the existing sparse store; production repository/WASM adoption remains in progress.

Actual borrowed query evaluator: [PR #112](evidence/ICELINES-QUERY-READ.md) supports identity-aware Constraint evaluation with independent original-outcome parity; EXP009 now connects MISER's mutable store to it.

Actual mutable query binding: [EXP-009](evidence/EXP-009.md) passes 273 constraints at all 81 corpus/churn checkpoints. Production repository/BrowserEngine ownership and full native/WASM/browser resource acceptance remain next.

Actual prepared-engine adoption: [EXP010](evidence/EXP-010.md) compares immutable original/default/sparse BrowserEngine implementations. Nine native processes preserve complete outputs and measure 38.09%/30.61% retained savings for initial/final eight-window states. The opt-in backend, actual WASM evidence and full browser/device gates have separate review boundaries.

Whole-browser follow-through: [EXP011](evidence/EXP-011.md) retains four complete fresh browser runs. Sparse saves 2.09 MiB private in one pair and regresses 14.36 MiB in the other; no repeatable whole-browser improvement is established and all 250 MiB checks fail. Separate attribution identifies substantial renderer/GPU costs. The backend stays opt-in; MISER-011 plans the next investigation.


[EXP012 rendering diagnostics](evidence/EXP-012.md) retain two complete diagnostic
workloads with no consistent release and insufficient short-stage sampling.
[Hosted sparse-browser follow-through](evidence/EXP-010.md) now passes in public
IceLines; private lab Linux execution remains blocked by account billing.


[EXP014 startup attribution](evidence/EXP-014.md) maps service/engine workers to the
app renderer and retains Chrome-owned UI costs. The [Rust streaming analyzer](examples/startup_attribution.rs)
discards unrelated trace events; all-target validation runs its identity guards.
This diagnostic does not satisfy the outstanding whole-browser budget.


[EXP015 allocator diagnostics](evidence/EXP-015.md) link original dump GUIDs to
exported IDs and preserve provider units/ownership without summing overlapping
roots. The Rust analyzer's optional `--allocators` mode and seven guards retain
legacy replay compatibility; this is diagnostic evidence, not a memory-budget pass.

[EXP016 full-workload allocator lifetimes](evidence/EXP-016.md) retain two failed and two completed captures; compositor accounting is nonmonotonic, with transient native loading/eviction costs still open. No normal resource acceptance.

[EXP017 digest buffer census](evidence/EXP-017.md) measures11.07MiB temporary clone inputs by8 packages and84.06MiB cumulatively through imports; a view-based digest candidate is next, with no implemented saving.

[EXP018 digest view trial](evidence/EXP-018.md) preserves corrected semantics and negative normal-memory results; the application trial was rejected/reverted. Acquisition/staging ownership remains next.

[EXP019 worker staging census](evidence/EXP-019.md) observes no catalog input cohort at75 in either instrumented run; handoff rewrite not selected. Normal process-cost attribution is next.

[EXP020 normal process attribution](evidence/EXP-020.md) adds markers only after sampling; all bytes remain counted and an unidentified73.72MiB transient contribution remains open. No memory-budget pass.

[EXP021 transient process metadata](evidence/EXP-021.md) retains two full enriched OS diagnostics: no observed ancestry mismatch, short UtilWin processes around9.7MiB, and original73.72MiB still unidentified. No normal accounting change or250MiB acceptance.

[EXP022 renderer owner inventory](evidence/EXP-022.md) finds identical5.20MiB first8 /3.73MiB after-import buffers and intact aliases in two diagnostics. No named10MiB JS owner lead or rewrite; next native source/repository ownership split.

[EXP023 native owner split](evidence/EXP-023.md) measures inactive repositories at about59% of sparse engine requested retention and69% default, with exact reversed-order/repeated components and pre-release parity. MISER-012 will prototype rebuild-on-selection; no realized saving or browser acceptance claimed.

[EXP024 cold resident prototype](evidence/EXP-024.md) realizes repeatable native59% sparse/69% default retention reductions, full95-state parity and <=15.574ms observed rebuilds. Isolated opt-in only; actual WASM/browser and production adoption remain next.

[EXP027 query timing boundaries](evidence/EXP-027.md) completes two instrumented full workloads: worker median about15ms versus65/67ms automated completion; worker dominance rejected in both, historical529ms unexplained and gates unchanged. [Consumer integration](evidence/INTEGRATION-2026-10-21.md) records111/112/113/115 merges and successful exact-master CI, separately from private lab/resource acceptance.

[EXP028 allocator children](evidence/EXP-028.md) streams retained renderer/GPU traces into36 checkpoint inventories. Large repeatable paths are overlapping aggregates; Blink layout-object9.8MiB family is an exploratory lead below the declared screen. No realized saving or changed acceptance.

[EXP029 viewport/layout linkage](evidence/EXP-029.md) rejects synchronous draw-layout as a rewrite lead:0/97 updating calls in each of two full diagnostics. Renderer layout events occur outside draw markers; contemporary after8 Blink25.6/3.3MiB variability prevents a stable retained-owner claim. No optimization or changed resource gate.

[EXP030 outer render](evidence/EXP-030.md) qualifies a targeted operation:97/97 renders contain exclusive native Layout in both diagnostics, while nested draws remain0. No memory saving yet; a cached pre-write scroll-position trial is proposed with explicit scroll/focus/print parity.

[EXP031 cached-scroll trial](evidence/EXP-031.md) rejects the synthetic component candidate:12 full-render Layout events in all four ABBA processes; outer work moves into nested draw. No eliminated layouts, memory saving or application adoption.

[EXP032 component batching](evidence/EXP-032.md) reduces full-render Layout12 to7 in both synthetic pairs, but [EXP033 full browser](evidence/EXP-033.md) has mixed private peaks (+0.266/-8.359MiB) and rejects a repeatable memory benefit. All250MiB comparisons fail; no application adoption.

[EXP034 natural idle](evidence/EXP-034.md) observes51.63/37.47MiB private decline after restart plus40s idle, with renderer/GPU contributions conserved. This qualifies lifetime investigation, not an optimization; original396/398MiB peaks and250MiB failures remain.

[EXP035 idle allocator screen](evidence/EXP-035.md) finds no repeated10MiB provider-family lead in two full instrumented diagnostics. The earlier large renderer decline does not repeat under this method; no causal explanation or memory saving established.

[EXP036 late observers](evidence/EXP-036.md) shifts whole-group idle deltas by29/25MiB in ABBA pairs, including observer-process costs. Renderer reclamation persists in all four runs; no app saving or explanation for035 flat renderer established.

[EXP037 native boxed stats](evidence/EXP-037.md) now measures21.34%/10.58% lower whole-engine native requested retention, lower construction peaks and full observed parity in ABBA pairs. Extra per-row allocations remain a tradeoff. Qualifies native adoption review only; WASM already boxes, browser research stays parked and250MiB remains unmet.
