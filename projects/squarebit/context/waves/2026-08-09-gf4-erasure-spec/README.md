# GF(4) Four-of-Two Erasure Specification Wave

Goal: freeze a small complete erasure-recovery workload over Squarebit field
symbols before Rust implementation.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Generator | review-complete | systematic 4x2 matrix | prove every row pair |
| Recovery | review-complete | first two survivors plus RREF | WP-SQ-021 |
| Extra survivors | review-complete | validate reconstructed codeword | detect inconsistency |
| Backends | review-complete | typed, packed, and X/Y RREF | exhaustive agreement |
| Capacity | review-complete | 4-bit message in 8-bit codeword | no information gain |
| Claims | review-complete | established code mathematics | architecture only later |

No new-code, defect-rate, physical reliability, error-correction, performance,
energy, density, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
