# Native boxed stats adoption review

MISER-015 follows the completed EXP037 trial. This is a consumer adoption
proposal, not another measurement experiment. Browser work remains parked.

The consumer implementation provides default-off `icelines-core/boxed-stats`.
It reuses the existing safe WASM representation and borrowed row API. Four
conditional selectors change; the full row, normalization, indexes, eviction
algorithm, serialization and send-sync policy remain intact. Cargo feature
unification makes this a build-wide choice for the same core package.

EXP037's eight per-season BrowserEngine repositories do not establish the same
savings for CLI/server repository occupancy and lifetimes. A global native
default would therefore overstate the evidence. Query latency, allocator overhead
and representative native workloads remain open before that decision. WASM
already boxes these rows, so no extra browser saving is claimed.

The proposed regression test reuses all 288 synthetic rich read-contract rows,
checking full typed and serialized values, borrowed views, optional payload
removal/restoration, roster cleanup, rejected fresh-window inserts and eviction.
The six-role consumer review is a single-agent review, not independent reviewers.

Consumer base: `393304d72518453a25371c4675356ceb3bee6dee`.
Consumer commit: `4d5764244dd7a2239a2496961397e715cf10a50c`.
Draft proposal: [ICELINES PR116](https://github.com/giodl73-repo/ICELINES/pull/116).
It is open and draft; no merge, deployment or default activation occurred.

Local Windows / Rust 1.95.0 validation passes in both native configurations:
1,183 core unit tests, five rich read/lifecycle tests and 18 engine tests, plus
strict all-target Clippy for core and engine. The final test refinement transfers
stints to a temporary team, preserving sum-to-totals while exercising removal
and restoration; the test and strict Clippy were rerun in both configurations.
Combined `boxed-stats,send-sync`, default WASM engine compilation, formatting
and diff checks also pass. Existing EXP037 instrumented snapshots and executables
were not modified. Separate A/B compiler caches were reused; no new memory
measurements were performed. Validation logs are under the local ignored
`target/native-boxed-adoption-20261022/` directory; the PR and consumer role review
record check scope. Hosted Linux/browser/Android testing was not run.

The first test compile incorrectly compared `PlayerIdentity` with `PartialEq`,
which it does not implement; changed the assertion to full serialized identity
comparison before passing. GitHub reported a GraphQL failure on PR creation, but
a read-back confirmed that PR116 had been created; no duplicate retry was issued.

MISER-015 remains in progress for adoption review and its representative workload
gates. The draft is a concrete opt-in implementation, not a global native default
recommendation. No new browser investigation or automatic benchmark campaign is
scheduled.

Owner subsequently requested finishing the validation steps. EXP038 and pulse02
now define a bounded native loader/career/query comparison against the unchanged
PR116 consumer commit. The experiment spec fixes workload, ordering, metrics and
regression screens before measurement. Both optimized builds and full-parity preflight checks now pass. Preflight ran
on a busy host and does not certify timing or memory gains. See the
[EXP038 checkpoint](EXP-038.md); acceptance captures have not started.

## Final native validation decision — 2026-10-23

[EXP038](EXP-038.md) now completes the promised actual native loader/career and
shared-query evaluation against unchanged PR116 code. All 12 processes have full
semantic parity. Requested retention falls 27.88%, 24.99% and 37.27%; process
private-byte deltas favor boxing in both pairs, though one difference is 8 KiB.
There are 1,031/1,120/1,516 extra construction allocation calls.

No repeatable >10% query regression appears in both reversed pairs, but 18 of 42
query series exceed 10% in one pair. The strict all-pairs default screen does not
pass. Accept the proposal for explicit opt-in use with these tradeoffs; keep the
native default inline. This concludes MISER-015 validation rather than deferring
another observer or retry campaign. Browser/Android and broad MISER-004 adoption
remain separate open work. The small MISER Linux lab workflow passed attempt 2;
it is not Linux validation of this ICELINES native workload.

Final PR read-back: PR116 is open and ready for review at
`f79351cdba42ce898d89e6c6acbbc6df4f6f50fa`. Its only changes after measured
commit 4d576424 are README/review documentation. The body now records EXP038's
actual results and limits. No hosted runs exist for this branch; no merge or
default activation occurred. The original draft status above is historical.

The owner's separate local-first cost policy is ready in
[ICELINES PR117](https://github.com/giodl73-repo/ICELINES/pull/117), commit
`b02fe9fab997fb140c01d9a8c60e85a606bcddf4`. All six workflows parse as manual-only;
local actionlint and workflow-contract checks passed before commit. No hosted
runs exist for that branch. It remains unmerged, so the default branch's automatic
triggers have not yet changed. Routine checks should be run locally.
