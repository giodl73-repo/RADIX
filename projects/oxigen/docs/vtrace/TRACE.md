# Trace Matrix

Requirements and matching numeric specification IDs are defined in
[REQUIREMENTS](REQUIREMENTS.md) and [SPECIFICATION_BASELINE](SPECIFICATION_BASELINE.md).
All rows use OX-ARCH-01 and OX-CR-01. Product evidence is absent, not passed.

| Need / scenario | Requirement | Specification | Design / interface | Implementation | Verification | Validation | Evidence / status |
|---|---|---|---|---|---|---|---|
| OX-N-01 / OX-C-01 | OX-REQ-001 | OX-SPEC-001 | OX-DES-02 / OX-IF-003 | None; WP-002 | OX-V-06, independent bypass tests | OX-VAL-01 | Pending; OX-PF-01, OX-I-01 |
| OX-N-02 / OX-C-02 | OX-REQ-002 | OX-SPEC-002 | OX-DES-03 / OX-IF-003 | None; WP-003 | OX-V-06, compile-fail and failure tests | OX-VAL-02 | Pending |
| OX-N-04 / OX-C-04 | OX-REQ-003 | OX-SPEC-003 | OX-DES-01/02/03 / OX-IF-003 | None; WP-001/002/003 | OX-V-06, costs and debug/ejection | OX-VAL-04 | Pending; OX-I-02 |
| OX-N-03 / OX-C-03 | OX-REQ-004 | OX-SPEC-004 | OX-DES-04 / OX-IF-004 | None; WP-004 conditional | OX-V-06, bounded teardown | OX-VAL-03 | Deferred; OX-PF-05, OX-I-03 |
| OX-N-04 / OX-C-04 | OX-REQ-005 | OX-SPEC-005 | OX-DES-02/03 / OX-IF-003 | None; syntax-conditional WP-002/003 | OX-V-06, source diagnostics | OX-VAL-04 | Pending |
| OX-N-04 / OX-C-01 | OX-REQ-006 | OX-SPEC-006 | Deferred / OX-IF-004 | None; future adapter package required | OX-V-06, owner contracts | OX-VAL-01 extension required | Deferred |
| OX-N-04 / OX-C-04 | OX-REQ-007 | OX-SPEC-007 | OX-DES-04 boundary / OX-IF-004 | None; future effect package required | OX-V-06, native escape tests | OX-VAL-04 extension required | Deferred; OX-PF-02 |
| OX-N-04 / OX-C-04 | OX-REQ-008 | OX-SPEC-008 | OX-DES-01 / OX-IF-002 | None; WP-001 then trials | OX-V-06, protocol and independent comparisons | OX-VAL-04 | Pending; OX-PF-03/04/06 |
| OX-N-04 / OX-C-05 | OX-REQ-009 | OX-SPEC-009 | Foundation / OX-IF-001 | Root docs, .roles, .pitfall, tools | OX-V-01 through OX-V-05 | OX-VAL-05 | See EVIDENCE; foundation-only |

See [WORK_PACKAGES](WORK_PACKAGES.md) for full OX-WP identifiers and gates,
[EVIDENCE](EVIDENCE.md) for executed results, and [REVIEW](REVIEW.md) for scope.
Structural convention checks do not close product pitfalls or invariants.
