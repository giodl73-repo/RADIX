# View Workload and Policy Specification Wave

Goal: freeze deterministic workload families and an LRU/FIFO comparison before
extending the bounded-view Rust model.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Families | review-complete | scans, hot sets, mixed views, invalidation, phase shift | WP-SQ-038 |
| Replacement | review-complete | deterministic LRU and FIFO | Rust trace |
| Matrix | review-complete | both orientations and every legal capacity | exact candidates |
| Scoring | held | retain unweighted vectors and null controls | sourced weights later |
| Selection | held | no automatic policy | later validation wave |

No runtime, instruction, hardware, atomicity, crash, physical, reduced-defect,
security, universal-winner, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
