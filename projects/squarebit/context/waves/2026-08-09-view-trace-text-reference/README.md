# View Trace Text V1 Reference Wave

Goal: exchange typed trace corpora as canonical text under explicit resource
limits without adding authentication or selection claims.

| Stage | Status | Result | Next |
|---|---|---|---|
| Serialize | implemented | canonical UTF-8, LF, lowercase hex | stable v1 bytes |
| Parse | implemented | strict ordered dependency-free grammar | in-memory boundary |
| Limits | implemented | bytes, records, per-trace/total ops, metadata | caller declared |
| Types | implemented | const shape, rows, addresses, masks, IDs revalidated | fail closed |
| Round trip | complete | typed equality and identical reserialization | reproducible corpus |
| Authenticity | held | no digest or signature | later custody layer |

Canonical and CRLF inputs produce the same canonical LF output. Malformed,
oversized, noncanonical, shape-mismatched, duplicate-ID, and typed-invalid
inputs return no corpus. Successfully parsed input remains eligible for eager-
controlled Pareto analysis.

No filesystem/network ingestion, source authentication, representativeness,
complete denial-of-service resistance, prediction, automatic selection,
runtime, hardware, physical, security outside this parser, or novelty claim is
authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
