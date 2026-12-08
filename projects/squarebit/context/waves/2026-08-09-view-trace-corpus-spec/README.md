# View Trace Corpus Specification Wave

Goal: freeze custody, arbitrary replay, explicit objectives, and Pareto
semantics before implementing corpus analysis.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Custody | review-complete | versioned typed records with unique IDs and origin metadata | WP-SQ-040 |
| Replay | review-complete | full candidate matrix plus eager control | Rust reference |
| Objectives | review-complete | caller declares metric and direction | exact aggregation |
| Frontier | review-complete | strict multiobjective dominance only | deterministic keys |
| Selection | held | frontier is not recommendation | later train/test spec |

No representativeness, authenticity, scalar winner, prediction, automatic
selection, runtime, hardware, physical, atomicity, crash, security,
reduced-defect, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
