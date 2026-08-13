# LLM Grouped Dot Reference Wave

Goal: implement exact groupwise factoring and determine whether its arithmetic
benefit is specific to Squarebit.

| Stage | Status | Result | Next |
|---|---|---|---|
| Direct | implemented | one reconstruction/multiply per weight | retained control |
| Axis | implemented | three shared products for additive codebook | exact output |
| Packed | implemented | identical arithmetic to axis path | null result retained |
| Interaction | implemented | fourth selected sum/product | arbitrary codebooks |
| Performance | held | access primitives are unweighted | hardware/kernel model |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
