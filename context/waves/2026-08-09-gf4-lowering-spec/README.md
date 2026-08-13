# GF(4) Lowering Specification Wave

Goal: freeze exact symbolic controls for the first GF(4) multiplication and
matrix bakeoff before implementing its trace engine.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Direct lowering | review-complete | 4 AND, 3 XOR, depth 3 | exhaustive oracle |
| Three-product lowering | review-complete | 3 AND, 4 XOR, depth 3 | expose Pareto trade |
| Packed lookup | review-complete | 1 lookup, 32-bit table | no gate-depth comparison |
| Matrix accounting | review-complete | first product initializes accumulator | deterministic trace |
| Claim boundary | review-complete | symbolic counts only | later measured weights |
| Rust trace | held | separate implementation package | WP-SQ-017 |

No physical-performance, ISA, SIMD, cache, density, energy, or novelty claim is
authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
