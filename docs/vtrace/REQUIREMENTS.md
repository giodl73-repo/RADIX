# Requirements

These are target experiment requirements, not implemented guarantees.
Owner for every row: OXIGEN maintainer; named roles own review, not external adoption.

| ID | Need / scenario | Requirement and rationale | Priority / disposition | Verification method |
|---|---|---|---|---|
| OX-REQ-001 | OX-N-01 / OX-C-01 | A supported checked value shall preserve its predicate through construction, mutation, and deserialization; prevent metadata-only assurance | P0 target | Independent invalid-value and bypass tests; OX-I-01, OX-PF-01 |
| OX-REQ-002 | OX-N-02 / OX-C-02 | A consuming transition shall reject invalid ordering and reuse while specifying ownership on failure | P0 target | Compile-fail cases plus runtime failure tests |
| OX-REQ-003 | OX-N-04 / OX-C-04 | Each supported lowering shall declare ownership, representation, allocation, and native import costs, and support native inspection/ejection | P0 target | Differential native tests, allocation measurement, debug/ejection rehearsal; OX-I-02 |
| OX-REQ-004 | OX-N-03 / OX-C-03 | A scoped-task candidate shall observe child termination or an explicit failure before reporting closure | P1 deferred lifecycle | Bounded independent teardown tests; OX-I-03, OX-PF-05 |
| OX-REQ-005 | OX-N-04 / OX-C-04 | Candidate diagnostics shall identify the originating source location and unsupported construct without relying solely on generated Rust locations | P0 syntax-conditional | Negative source fixtures and diagnostic mapping tests |
| OX-REQ-006 | OX-N-04 / OX-C-01 | Descriptor/compatibility adapters shall preserve owner identities and unknown/unsupported distinctions without adding a manually editable mirror | P1 deferred integration | Owner contract fixtures and compatibility comparisons |
| OX-REQ-007 | OX-N-04 / OX-C-04 | Unknown native effects shall not be classified as checked or pure; authority and freshness remain explicit runtime obligations | P0 boundary; effect implementation deferred | Native escape negative cases and adapter inspection; OX-PF-02 |
| OX-REQ-008 | OX-N-04 / OX-C-04 | Promotion shall use matched direct/enhanced Rust baselines, predeclared thresholds, independent oracles, and all-cost/negative evidence | P0 experiment acceptance | Preregistered protocol and complete trial review; OX-PF-03/04/06 |
| OX-REQ-009 | OX-N-04 / OX-C-05 | Foundation shall give contributors resolved navigation, license scope, doctrine, roles, and standalone checks | P0 current foundation | Foundation check, official convention checks, onboarding walkthrough |

OX-REQ-008 is an experiment acceptance constraint; OX-REQ-009 is contributor
infrastructure. Neither creates an OXIGEN product command or runtime feature.
All product-target rows have absent implementation evidence in this foundation.
