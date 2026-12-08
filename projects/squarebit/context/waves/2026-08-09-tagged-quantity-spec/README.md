# Tagged Quantity Specification Wave

Goal: define X-as-value/Y-as-descriptor semantics for units, conversion, and
source provenance without conflating them or claiming free atomicity.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Lane interpretation | review-complete | word-level descriptor ID | bounded Rust reference |
| SI compatibility | review-complete | quantity kind plus seven dimensions | exact registry |
| Conversion | review-complete | lookup returns checked affine transform | no implicit rounding |
| Source | review-complete | separate provenance policy | derived descriptor control |
| Atomicity | review-complete | whole-word contract required | packed atomic baseline |
| General registry | held | start with bounded units and sources | WP-SQ-024 |

No physical-performance, full SI coverage, metrological traceability, human
defect-rate, whole-word atomicity, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
