# GF(4) Lowering Reference Wave

Goal: implement exact symbolic traces for direct coefficient, three-product,
and packed-table GF(4) multiplication and rectangular matrix products.

| Stage | Status | Result | Next |
|---|---|---|---|
| Scalar equivalence | complete | all 16 pairs agree | retain oracle |
| 2-by-2 matrix equivalence | complete | all 65,536 matrix pairs agree | extend workloads |
| Direct coefficient | complete | 4 AND versus 3 XOR | parameterized hardware model |
| Three product | complete | 3 AND versus 4 XOR | parameterized hardware model |
| Packed LUT16 | complete | lookup remains incomparable | concrete memory control |
| Performance | held | no unconditional winner | SIMD/compiler/device wave |

No physical-performance, native-operation, ISA, SIMD, cache, density, energy,
or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
