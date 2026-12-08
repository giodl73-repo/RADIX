# GF(4) Matrix Specification Wave

Goal: define one Squarebit as a typed four-element field symbol and freeze
matrix semantics and controls before implementation.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Algebra selection | review-complete | polynomial-basis `GF(4)` | preserve typed mode |
| Representation | review-complete | X is constant; Y is alpha coefficient | test all values |
| Scalar laws | review-complete | XOR addition; reduced polynomial product | exhaustive Rust tests |
| Matrix semantics | review-complete | row/column topology over field symbols | implementation wave |
| Prior art | review-complete | field, matrices, and coding uses are established | claim only architecture work |
| Rust code | held | separate implementation package required | WP-SQ-015 |

No novelty, physical nativeness, performance, density, or error-correction
advantage is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
