# Lazy State View Reference Wave

Goal: implement granular demand-materialized opposite views and retain their
cache locality, invalidation, and occupancy tradeoffs.

| Stage | Status | Result | Next |
|---|---|---|---|
| Row-primary | implemented | individual plane cache slices | bounded cache |
| Plane-primary | implemented | individual row cache slices | bounded cache |
| Exhaustion | complete | 12,800 two-operation lazy traces match eager | longer phases |
| Repeated read | implemented | one miss/fill, then direct hit | locality sweeps |
| Writes | implemented | granular invalidation and opposite write allocation | eviction interaction |
| Storage | implemented | initial, peak, and final bits retained | capacity policy |
| Winner | none | locality trades reconstruction against retained storage | sourced weights |

No optimality, automatic-policy, atomicity, crash, runtime, physical,
reduced-defect, capacity, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
