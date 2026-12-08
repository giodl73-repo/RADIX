# Mission

Scope: OXIGEN foundation and evaluation of checked semantics for native Rust.
Status: target experiment; no product implementation.

## Need and users

| Need | User | Desired outcome |
|---|---|---|
| OX-N-01 | Rust maintainer and AI coding agent | Preserve value invariants through ordinary edits and untrusted input |
| OX-N-02 | Library author | Express valid state transitions without repetitive ownership plumbing |
| OX-N-03 | Runtime author | Make parent/child task lifetime obligations explicit |
| OX-N-04 | Reviewer and adopter | Understand guarantees and total cost well enough to reject an unhelpful abstraction |

## Operating context

Local Rust repositories with owner-maintained tests and native build tools.
Study matched maintenance tasks in direct Rust, enhanced Rust, and a minimal
syntax candidate. Selected external repositories are task candidates only;
their maintainers retain behavior, authority, and adoption decisions.

## Constraints and non-goals

Retain Rust's covered memory and data-race safety; do not infer algorithmic
correctness, authority, termination, or authenticity from compilation.
Keep allocation and interoperability choices explicit. No new borrow checker,
VM, GC, generic workflow runtime, schema mirror, or compulsory migration.
Use original/rights-cleared tasks and preserve native debugging and ejection.

## Success criteria

| Criterion | Validation method | Present evidence |
|---|---|---|
| OX-SC-01 | Independent invalid-input and illegal-transition cases reject bad programs/values | Planned; no implementation |
| OX-SC-02 | Matched maintenance trials beat the strongest Rust baseline on predeclared primary metrics without unacceptable cost regressions | Planned; thresholds set before trials |
| OX-SC-03 | Maintainer can inspect output, diagnose a failure, and remove OXIGEN | Planned native debugging/ejection rehearsal |
| OX-SC-04 | A contributor can identify scope, next work, license, and checks | Foundation onboarding walkthrough |

A library-only result, narrower tooling, or stopping the language experiment
is a valid outcome. The current authorized deliverable is the foundation.
