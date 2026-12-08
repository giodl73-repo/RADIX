# Pulse 02: finish native adoption validation

Owner requested completion of PR116 validation. Apply miser-pulse/research to
EXP038: production native loading/career occupancy, optimized shared-query
timing, requested allocations and Windows process memory. Six single-agent
review lenses; no delegation, browser experiment, default change or deployment.

The fixed spec is [EXP038](../../../../experiments/EXP-038-native-adoption-validation.md).
Use unchanged PR116 consumer source and locked versions; keep the first harness
compile failure (borrowed team string needed an owned projection). No acceptance
samples preceded that correction. Commit producer before captures; one ABBA pass
per workload after both builds and quiet-host check. Record negative and
inconclusive screens. Finish by updating the adoption decision, tracker and PR.

Completed: one fixed 12-process native ABBA pass, complete parity and lower
requested retention in all workloads. The all-pairs latency screen is inconclusive;
keep boxing opt-in and the native default inline. Final evidence and six lenses
are in evidence/EXP-038.md. MISER-015 and Linux lab validation MISER-008 are done;
browser/Android acceptance remains separate. No follow-on campaign is scheduled.
