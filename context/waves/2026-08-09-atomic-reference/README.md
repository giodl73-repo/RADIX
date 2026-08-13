# Atomic Squarebit Reference Wave

Goal: implement the admitted atomic state-transition contract over Rust's
ordinary packed `AtomicU8`, establishing the strongest software baseline before
any native Squarebit comparison.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Atomicity specification | complete | WP-SQ-006A fixed point reached | preserve contract |
| Packed atomic representation | complete | ordinary `AtomicU8`, not native hardware | preserve baseline label |
| Full `CAS.XY` | complete | coherent observed state and work on failure | future cost bakeoff |
| Guarded axis operations | complete | CAS loop with retry accounting | future native comparison |
| Native Squarebit comparison | held | requires circuit or parameterized primitive | future bakeoff |

No native-instruction, lock-free-progress, fairness, energy, area, or physical
performance claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
