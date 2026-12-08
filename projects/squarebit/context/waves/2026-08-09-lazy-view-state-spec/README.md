# Lazy State View Specification Wave

Goal: freeze granular demand-materialized row/plane caches and their storage,
fill, hit, and invalidation accounting.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Row-primary | review-complete | cache individual planes | WP-SQ-034 |
| Plane-primary | review-complete | cache individual rows | WP-SQ-034 |
| Misses | review-complete | materialize one requested slice | Rust trace |
| Writes | review-complete | granular invalidation plus opposite write allocation | Rust trace |
| Storage | review-complete | initial, peak, and final representation bits | no free cache |
| Eviction | held | first cache is unbounded up to eager size | later wave |

No optimality, automatic-policy, atomicity, crash, runtime, physical,
reduced-defect, capacity, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
