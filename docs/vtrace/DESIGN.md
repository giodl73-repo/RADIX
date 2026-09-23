# Evaluation Design

OX-DES-01 implements the experiment plan for OX-REQ-001/002/003/005/008.
This is an evaluation design, not a settled parser or lowering design.

## Matched comparisons

OX-WP-001 selects owner-relevant maintenance tasks, then freezes independent
acceptance tests before constructing candidates. Compare direct Rust, enhanced
Rust (libraries, derives, lints), and only then the smallest syntax candidate.
Keep task semantics, tool access, time budget, and acceptance tests comparable.
Record model/version, prompts, toolchain, attempts, failures, exclusions, and
operator interventions. Control ordering/learning effects and repeat trials.

Predeclare primary metrics, sample size, stop rules, numeric improvement and
non-regression thresholds before seeing candidate results. Measure correctness,
time to accepted change, review/debug effort, setup and generated maintenance,
compile/runtime costs, allocations, and ejection effort. Source length is a
secondary observation, not the acceptance criterion. Until this protocol is
frozen, no comparative productivity claim is valid.

## Checked values

OX-DES-02 / OX-WP-002: choose a small supported predicate set. Specify failure
values and enforce every constructor, mutation and deserialization path.
Probe boundary values, invalid decoding, aliases, and native escape paths.
Runtime checks must be distinguished from compile-time rejection. An annotation
with no enforcement is metadata. Unsupported predicates must be explicit.

## Consuming transitions

OX-DES-03 / OX-WP-003: specify legal state moves, payload/resource ownership,
and the value returned on each failure. Include compile-fail use-after-move and
invalid ordering tests, runtime error cases, native interop, and a debug/ejection
rehearsal. Rust's affine ownership does not imply exactly-once completion.
No silent cloning, allocation, boxing, or shared ownership to bypass borrowing.

## Deferred decisions

OX-DES-04 / OX-WP-004: scoped work needs runtime-specific cancellation, joining,
panic, blocking-work, timeout and detach semantics. A cancel flag or Drop is not
termination evidence. Effects and descriptor adapters remain separately deferred
under OX-SPEC-006/007; typed paths cannot alone guarantee live OS authority.

Retain a library-only result when it achieves the benefit. Narrow or stop when
correctness, total cost, native inspection, or maintainability gates fail.
Promotion requires independent oracle evidence and maintainer review; the
foundation's same-agent review is not that acceptance.
