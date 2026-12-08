# LLM Quantization Reference Wave

Goal: implement exact four-entry codebook decompositions and capacity-matched
matrix-vector lowering controls without promoting counts to LLM performance.

| Stage | Status | Result | Next |
|---|---|---|---|
| Codebooks | implemented | additive iff parallelogram identity | retain rejection |
| Generality | implemented | interaction reconstructs arbitrary fixture | checked coefficients |
| Matvec | implemented | four lowerings agree on uniform exhaustive set | real tensors later |
| Trace | implemented | lookup-versus-axis cost vector retained | no weighted winner |
| LLM quality | held | no model/corpus evaluation | sourced later wave |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
