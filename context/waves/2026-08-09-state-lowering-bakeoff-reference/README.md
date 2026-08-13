# State Lowering Bakeoff Reference Wave

Goal: implement the reviewed graph and workflow state kernels independently
across four storage organizations and retain the complete bounded comparison.

| Stage | Status | Result | Next |
|---|---|---|---|
| Packed rows | implemented | direct `u128` row guards and updates | larger workflow |
| Bit planes | implemented | direct `u128` population masks, bounded to 128 items | multiword planes |
| Scalar cells | implemented | transparent `[item][dimension]` control | retain oracle role |
| Sparse planes | implemented | sorted active-item lists and mutation counts | density sweeps |
| Graph round | exhaustive | every valid two-item state and all 16 relations agree | adjacency layouts |
| Workflow claim | exhaustive | all 256 states and four selections agree | lifecycle sequence |
| Winner | none | retained event vectors are incomparable without weights | sourced cost model |

No runtime, instruction-count, physical, universal-winner, atomicity,
reduced-defect, capacity, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
