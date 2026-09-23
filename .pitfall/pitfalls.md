# OXIGEN Pitfalls

## OX-PF-01: Metadata mistaken for proof

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** AI author.
**Task:** use an invariant annotation.
**Surface:** descriptor or generated API.
**Likely mistake:** treat descriptive text as an enforced property.
**Consequence:** invalid values cross a supposedly checked boundary.
**Owner:** rust-semantics-reviewer.
**Pattern:** treat descriptive text as an enforced property.
**Detection difficulty:** Metadata looks authoritative and compiles cleanly.
**Structural solution required:** Keep descriptor metadata separate from checked construction and prove each supported predicate.
**Test required:** OX-REQ-001 / OX-WP-002; no product prevention is claimed.

## OX-PF-02: Native escape bypasses capabilities

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** compiler author.
**Task:** call native code from checked syntax.
**Surface:** native import or filesystem adapter.
**Likely mistake:** mark an unknown effect as pure or permanently authorized.
**Consequence:** ambient I/O or stale authority bypasses the declared guarantee.
**Owner:** security-boundary-reviewer.
**Pattern:** mark an unknown effect as pure or permanently authorized.
**Detection difficulty:** The visible wrapper can be typed while native behavior is outside coverage.
**Structural solution required:** Reject unsupported effect claims; specify trusted imports and retain runtime freshness checks.
**Test required:** OX-REQ-007 / deferred effect design; no product prevention is claimed.

## OX-PF-03: Generation costs more than direct Rust

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** maintainer.
**Task:** change a small shared record.
**Surface:** DSL, binding, generated diff, tests.
**Likely mistake:** count one authored line and ignore generator maintenance.
**Consequence:** adoption increases setup and review work.
**Owner:** adoption-skeptic.
**Pattern:** count one authored line and ignore generator maintenance.
**Detection difficulty:** Generated Rust can be correct while the product tradeoff is negative.
**Structural solution required:** Compare all costs against direct and enhanced Rust, with ejection and failure results.
**Test required:** OX-REQ-008 / OX-WP-001; no product prevention is claimed.

## OX-PF-04: Generator certifies itself

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** test author.
**Task:** verify a lowering.
**Surface:** generated tests and expected outputs.
**Likely mistake:** derive both output and oracle from the same faulty rule.
**Consequence:** systematic semantic errors pass every generated test.
**Owner:** verification-engineer.
**Pattern:** derive both output and oracle from the same faulty rule.
**Detection difficulty:** Agreement is expected when implementation and oracle share a mistake.
**Structural solution required:** Retain independent native owner tests and adversarial cases authored before the candidate.
**Test required:** OX-REQ-008 / OX-WP-001; no product prevention is claimed.

## OX-PF-05: Cancellation is reported as completion

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** runtime author.
**Task:** close a parent scope.
**Surface:** child task or process tree.
**Likely mistake:** check a cancel flag without joining or observing teardown.
**Consequence:** background work retains memory or continues external effects.
**Owner:** runtime-lifecycle-reviewer.
**Pattern:** check a cancel flag without joining or observing teardown.
**Detection difficulty:** Memory-safe futures may remain parked and resource cycles may persist.
**Structural solution required:** Require scoped ownership, bounded observable teardown, and explicit detached behavior.
**Test required:** OX-REQ-004 / OX-WP-004; no product prevention is claimed.

## OX-PF-06: Private or stale evidence becomes a public claim

**Status:** OPEN
**Domain:** Native Rust authoring and language experimentation.
**Actor:** maintainer.
**Task:** publish a result or dependency snapshot.
**Surface:** research report, imported fixture, or gitlink.
**Likely mistake:** reuse unreviewed source rights or an unreachable revision.
**Consequence:** users cannot reproduce evidence or receive material outside its permitted scope.
**Owner:** evidence-custodian.
**Pattern:** reuse unreviewed source rights or an unreachable revision.
**Detection difficulty:** A local path or a complete-looking receipt can hide missing rights and remote reachability.
**Structural solution required:** Record source revision and rights, review publication scope, push child first, and preserve failed results.
**Test required:** OX-REQ-008 / OX-WP-001; no product prevention is claimed.
