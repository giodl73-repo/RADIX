# View Trace Text V1 Specification Wave

Goal: freeze a canonical bounded interchange format before parsing trace files.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Grammar | review-complete | strict ordered lines, typed numeric fields | WP-SQ-042 |
| Metadata | review-complete | UTF-8 encoded as lowercase hex | bounded decoder |
| Shape | review-complete | serialized shape must equal const generics | fail closed |
| Limits | review-complete | bytes, records, per-trace/total ops, metadata | pre-allocation checks |
| Authenticity | held | format is custody, not authentication | signed artifacts later |

No source-authenticity, representativeness, filesystem-safety, complete DoS,
prediction, selection, runtime, hardware, physical, security, or novelty claim
is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
