# Feature View-Policy Holdout Reference Wave

Goal: test whether a pre-outcome dimensional-access feature improves the static
policy baseline while retaining explicit fallback and oracle boundaries.

| Stage | Status | Result | Next |
|---|---|---|---|
| Feature | implemented | row/plane operation counts only | pre-replay classification |
| Models | implemented | row, balanced, plane class keys with all ties | observed classes only |
| Mixed shift | simulated | static miss loss 6; feature loss 0 | observed-class repair |
| Missing class | simulated | fallback preserves static miss regret 9 | no extrapolation |
| Oracles | implemented | class and per-trace evaluation-only losses | regret bounds retained |
| Switching | held | no runtime/per-operation transition cost | later control |

The feature selector repairs mixture shift only when both access classes were
present in training. It does not infer an unseen class policy and therefore
reproduces the static failure through explicit fallback.

No optimal-feature, representativeness, statistical future-prediction,
online/per-operation adaptation, switching-overhead, sourced-weight, runtime,
hardware, physical, security, reduced-defect, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
