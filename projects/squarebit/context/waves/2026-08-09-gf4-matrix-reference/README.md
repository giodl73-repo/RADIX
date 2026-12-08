# GF(4) Matrix Reference Wave

Goal: implement the WP-SQ-014 field and matrix contract as a deterministic,
dimension-safe Rust reference.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Scalar type | complete | distinct `Gf4` polynomial-basis type | preserve conversions |
| Field laws | complete | exhaustive over all four values and triples | retain as oracle |
| Matrix type | complete | const-generic row/column-safe products | extend only by new specs |
| Grid bridge | complete | exact cell-for-cell conversion | charge conversion in bakeoffs |
| Validation | complete | strict Rust and repository gates pass | benchmark lowering wave |
| Performance | held | no cost result in reference code | preregister trace controls |

No native-instruction, physical-cell, coding, reliability, novelty, or
performance claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
