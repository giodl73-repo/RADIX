# Wave: useful Rust structure experiments

Return MISER to measured Rust ownership/layout work. Browser-observer research is
parked after EXP036;250MiB remains unmet and historical evidence stays intact.
The deferred post-idle snapshot proposal is not scheduled. No new browser capture,
observer framework or default change is authorized by this wave.

Start with EXP037: actual native StatsRepository inline versus boxed SeasonStats
HashMap values. Existing EXP002/023 owners justify the target; WASM already boxes
these values, but that does not prove native benefit. Preserve all fields, keys,
borrowed reads, indexes, source/export and eight-window behavior.

Stopping rule: one simple candidate, one source/correctness correction at most,
then one fixed ABBA measurement pass. No follow-on observer campaign. Reject if
full parity fails or paired retained/peak screen fails. A positive native screen
allows a separately scoped adoption proposal, not automatic deployment.

Keep evidence proportional: source diff/hashes, four raw reports/build/check logs,
functional comparison and six single-agent role lenses. Reuse existing tools;
add machinery only for an observed correctness risk. No large corruption matrix
for unchanged instrumentation. Allocation bytes, RSS and browser acceptance differ.

Outcome: EXP037 implemented/unmeasured. First baseline tests lacked current root
example fixtures; corrected once. Corrected baseline compile exhausted disk before
any test pass/candidate build/capture. Stop; no candidate verdict. Compiler-cache
cleanup automatically rejected, no deletion. MISER014 blocked; see evidence/EXP-037.md.

Final measured EXP037: one actual-engine ABBA pass, retained native bytes21.34%/10.58% lower and construction peaks24.09%/23.61% lower, complete outputs identical. Extra6304/48674 allocation calls; no large time penalty here, no speed claim. Both variants1183+18 tests/Clippy pass. Setup exceeded intended correction budget (cache/lint/operational fixes), all failures/invalid B retained; no candidate/threshold change or repeated measurement. Close trial; qualify native adoption review only. WASM already boxes; browser parked/250MiB unmet.

Adoption review: [ICELINES draft PR116](https://github.com/giodl73-repo/ICELINES/pull/116)
adds default-off native `boxed-stats` and rich repository lifecycle coverage.
Both native configurations pass local core/read/engine suites and strict Clippy;
WASM and send-sync compatibility checks pass. MISER015 tracks the still-open
representative native/query-performance gates; no global default or browser
activation. See [review record](../../../evidence/NATIVE-BOXED-ADOPTION.md).

Owner requested finishing validation: [pulse02](pulses/pulse-02.md) scopes EXP038
to native production loader/career repositories and shared-query latency, with
requested/process memory and complete parity. This explicitly continues native
adoption validation; it does not resume the parked browser observer campaign.
