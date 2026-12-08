# GF(4) Four-of-Two Erasure Reference Wave

Goal: implement a complete two-message/four-code-symbol erasure workload and
verify it exhaustively across all admitted elimination backends.

| Stage | Status | Result | Next |
|---|---|---|---|
| Encoding | complete | four declared generator equations | trace later |
| Generator rank | complete | all six row pairs span message | retain invariant |
| Erasure recovery | complete | every mask with at least two survivors | generalize cautiously |
| Backend agreement | complete | typed, packed, and X/Y agree | retain oracle |
| Corruption handling | complete | complete-word single corruptions detected | no correction claim |
| Performance | held | encoding/checking not lowered | end-to-end cost wave |

No new-code, unknown-error-correction, physical reliability, native-operation,
performance, energy, density, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
