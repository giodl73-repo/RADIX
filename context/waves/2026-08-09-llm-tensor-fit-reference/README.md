# LLM Real-Tensor Fitness Reference Wave

Goal: measure additive four-state codebook fitness on the frozen trained-model
sample with verified provenance.

| Stage | Status | Result | Next |
|---|---|---|---|
| Source | implemented | pinned digest verified | raw file ignored |
| Baseline | implemented | global scalar four-means | 6,144 groups |
| Projection | implemented | weighted additive constraint | nearest reassignment |
| Result | implemented | +0.8866 points SSE/energy | constrained optimum |
| Quality | held | no perplexity or activation weighting | later wave |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
