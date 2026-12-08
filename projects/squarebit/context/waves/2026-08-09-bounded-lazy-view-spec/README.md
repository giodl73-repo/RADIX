# Bounded Lazy View Specification Wave

Goal: add explicit cache capacity and deterministic LRU semantics before
implementing phase-locality and thrashing traces.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Capacity | review-complete | complete secondary slices; zero is bypass control | WP-SQ-036 |
| Replacement | review-complete | deterministic LRU, index tie-break | Rust trace |
| Writes | review-complete | granular invalidation plus capacity-bound allocation | Rust trace |
| Accounting | review-complete | eviction, invalidation, bypass remain distinct | phase fixtures |
| Optimality | held | LRU is one control, not an optimum | later policies |

No optimality, automatic-policy, atomicity, crash, runtime, physical,
reduced-defect, capacity, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
