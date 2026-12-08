# GF(4) Elimination Specification Wave

Goal: freeze a canonical Gaussian-elimination experiment that tests semantic
clarity and verification burden across typed, packed, and X/Y representations.

| Stage | Status | Decision | Next |
|---|---|---|---|
| RREF algorithm | review-complete | first pivot, complete rows, canonical result | Rust oracle |
| Typed backend | review-complete | field operations remain abstract | compare invariants |
| Packed backend | review-complete | validate raw bytes, LUT arithmetic | strongest typed control later |
| X/Y backend | review-complete | three-product multiply, one-XOR inverse | trace exact primitives |
| Verification | review-complete | exhaust all 4,096 2x3 matrices | WP-SQ-019 |
| Bug claim | review-complete | safety evidence is not defect-rate evidence | preserve boundary |

No human defect-rate, physical reliability, native-operation, performance, or
novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
