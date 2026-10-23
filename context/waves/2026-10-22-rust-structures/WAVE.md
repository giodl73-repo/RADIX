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
