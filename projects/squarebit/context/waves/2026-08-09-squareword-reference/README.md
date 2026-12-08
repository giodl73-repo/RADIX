# Squareword Arithmetic Reference Wave

Goal: implement the smallest Rust correctness model for the admitted
Squareword lane and complex operators.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Specification dependency | complete | WP-SQ-006A fixed point reached | preserve semantics |
| Lane representation | complete | two `DimBit<N>` lanes | preserve typed conversion |
| Carry operators | complete | independent modular X/Y chains | future cost traces |
| Complex operators | complete | direct and Gauss agree exhaustively over `B^3 x B^3` | future widening modes |
| Performance claim | held | reference behavior has no native-cost meaning | future trace wave |

No speed, native-instruction, atomic-word, precision, or physical-performance
claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
