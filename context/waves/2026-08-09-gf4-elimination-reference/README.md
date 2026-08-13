# GF(4) Elimination Reference Wave

Goal: implement canonical RREF across typed field, validated packed lookup, and
explicit X/Y coefficient backends and compare their verification properties.

| Stage | Status | Result | Next |
|---|---|---|---|
| Canonical RREF | complete | rank, pivots, and complete-row operations | solution semantics |
| Exhaustive 2x3 domain | complete | all 4,096 inputs agree across backends | larger deterministic cases |
| Structural verification | complete | RREF laws and idempotence hold | retain oracle |
| Typed safety | complete | algebra mixing and invalid field states excluded | packed newtype control |
| X/Y inverse | complete | nonzero inverse is one coefficient XOR | device-weight hypothesis |
| Defect-rate claim | held | no human or mutation evidence | preregister separate study |

No human defect-rate, physical reliability, native-operation, performance,
energy, density, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
