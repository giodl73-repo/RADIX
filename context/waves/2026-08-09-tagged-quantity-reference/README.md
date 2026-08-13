# Tagged Quantity Reference Wave

Goal: implement a bounded exact X-value/Y-descriptor registry and demonstrate
unit-aware arithmetic and explicit source policy through `SquareWord<32>`.

| Stage | Status | Result | Next |
|---|---|---|---|
| Word mapping | complete | signed i32 X, u32 descriptor Y | packed 64-bit control |
| Registry | complete | versioned bounded units and sources | prior-art review |
| Conversion | complete | exact scale/offset, no implicit rounding | extend registry carefully |
| Quantity rules | complete | dimensions, kinds, points, intervals | multiplication/division spec |
| Provenance | complete | reject, preserve, or derive | general lineage held |
| Atomicity | held | no whole-word atomic guarantee | matched atomic bakeoff |

No complete-SI, metrological-traceability, physical-performance, whole-word
atomicity, human defect-rate, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
