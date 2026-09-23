# Architecture

OX-ARCH-01: foundation only. No product packages exist.

| Element | Responsibility | Requirements | Evidence / risk |
|---|---|---|---|
| Repository docs and checks | Contributor navigation, rights, review and doctrine | OX-REQ-009 | Standalone check and onboarding inspection; not semantic assurance |
| Matched task corpus (planned) | Independent native oracles and maintenance tasks | OX-REQ-008 | Freeze before candidate trials; avoid shared-oracle bias |
| Checked-value experiment (planned) | Supported predicates and guarded entry paths | OX-REQ-001/003/005 | Negative and differential tests; mutation/decoding bypass risk |
| State experiment (planned) | Legal moves and ownership on failure | OX-REQ-002/003/005 | Compile-fail and runtime tests; implicit clone risk |
| Lifecycle experiment (conditional) | Scope ownership and observable teardown | OX-REQ-004 | Runtime-specific bounded tests; no universal termination promise |
| Native/descriptor boundaries (deferred) | Trusted imports and compatibility | OX-REQ-006/007 | Owner contracts required before integration |

Candidate data flow: reviewed task and native oracle -> direct/enhanced Rust
baseline -> optional syntax prototype -> native Rust -> independent checks and
cost record. Candidate-derived expected output cannot be the sole oracle.

Persist original task inputs, source revisions/rights, toolchain and model
configuration, failed trials, generated Rust where applicable, and measurements.
Do not import private portfolio source into this repository without review.

Package boundary: docs, specs, doctrine, and tools are local foundation surfaces.
OX-WP-001 must choose isolated experiment directories and exact Rust validation
profiles before adding Cargo manifests. No TRACKER-relative dependencies.
RUNE, CRAFT, Codeprints, and FERRIS are precedents, not runtime dependencies.
There is no shared intermediate representation or compiler architecture decision.
