# OXIGEN Review Panel

Use the smallest set of lenses matching the stage. Findings name severity, file,
requirement/pitfall, evidence, owner, and disposition. No unresolved critical or
major actionable finding may silently carry into the next stage.

| Role | Scope |
|---|---|
| [Systems Engineer](parliament/systems-engineer.md) | mission, requirements, architecture |
| [Rust Semantics Reviewer](parliament/rust-semantics-reviewer.md) | ownership, validation, lowering |
| [Runtime Lifecycle Reviewer](parliament/runtime-lifecycle-reviewer.md) | concurrency, cancellation, resources |
| [Verification Engineer](parliament/verification-engineer.md) | tests, traceability, validation |
| [Evidence Custodian](parliament/evidence-custodian.md) | provenance, licensing, claims |
| [Adoption Skeptic](parliament/adoption-skeptic.md) | evaluation, ergonomics, performance |
| [Configuration Steward](parliament/configuration-steward.md) | change-control, releases, reproducibility |
| [Security Boundary Reviewer](parliament/security-boundary-reviewer.md) | effects, authority, native-interop |

## Tensions and order

Systems Engineering establishes need; Rust Semantics and Security test the
guarantee boundary; Runtime Lifecycle tests lifetime-of-work claims; Verification
tests falsifiability; Evidence Custody checks provenance; Adoption Skeptic checks
total cost; Configuration Steward closes the recorded scope.

Convenience cannot overrule correctness. A clean record is not evidence of
usefulness. Route OX-PF-01/02 to semantics and security, OX-PF-03/04 to skepticism
and verification, OX-PF-05 to lifecycle, OX-PF-06 to custody/configuration.
Requirements, V&V, assurance, security/privacy, risk, source custody, and change
control are covered by these lanes. Domain certification is out of scope.

When one agent simulates the roles, record that explicitly; roles are lenses,
not independent participants or approvals.
