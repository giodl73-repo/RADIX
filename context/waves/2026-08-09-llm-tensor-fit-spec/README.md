# LLM Real-Tensor Fitness Specification Wave

Goal: freeze a trained-model source and a non-cherry-picked reconstruction
experiment before downloading or fitting weights.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Source | review-complete | pinned SmolLM2-135M BF16 | verify SHA-256 |
| Sample | review-complete | 12 tensors, two group sizes, stratified groups | WP-SQ-054 |
| Baseline | review-complete | global optimal scalar four-means | exhaustive fitter |
| Squarebit | review-complete | weighted additive projection | report penalty |
| Quality | held | reconstruction is not perplexity | later evaluation |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
