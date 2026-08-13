# View Trace Corpus Reference Wave

Goal: replay provenance-bearing arbitrary programs and compute conditional
Pareto frontiers without hidden weights or a selected winner.

| Stage | Status | Result | Next |
|---|---|---|---|
| Custody | implemented | schema-v1 typed corpus, unique IDs, explicit origins | serialization later |
| Replay | implemented | full policy matrix plus eager semantic control | external traces later |
| Objectives | implemented | unique ordered metric/direction pairs | no inferred utility |
| Aggregation | implemented | checked `u128` totals, record-order invariant | per-corpus evidence |
| Frontier | implemented | strict dominance, equal vectors retained | no recommendation |
| Selection | held | no rank, probability, or selected key | train/test spec later |

The plane-scan control demonstrates conditionality: minimizing cache misses
leaves all eight plane-primary candidates tied; reversing the declared
direction moves the frontier entirely to row-primary candidates. The
capacity-two pressure trace retains both a higher-storage/higher-hit candidate
and canonical-storage direct-view candidates. Neither result is a universal
winner.

No source authenticity, corpus representativeness, serialization safety,
weights, prediction, automatic selection, runtime, hardware, physical,
atomicity, crash, security, reduced-defect, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
