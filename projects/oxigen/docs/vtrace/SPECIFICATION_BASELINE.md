# Specification Baseline

Baseline: foundation v0, 2026-09-23. This is not a language version.

| ID | State | Requirement | Controlled behavior / disposition |
|---|---|---|---|
| OX-SPEC-001 | target | OX-REQ-001 | A checked-value prototype must declare its supported predicate set and all construction/mutation/decoding paths before claiming enforcement |
| OX-SPEC-002 | target | OX-REQ-002 | A state prototype specifies legal transitions, payload moves, failed-transition ownership, and compile-fail cases |
| OX-SPEC-003 | target | OX-REQ-003 | Each prototype declares native interop and representation costs; emitted source stays inspectable and removable |
| OX-SPEC-004 | unknown / deferred | OX-REQ-004 | Runtime, cancellation, detach, panic, blocking-work, and shutdown semantics require a later lifecycle design |
| OX-SPEC-005 | target / syntax-conditional | OX-REQ-005 | Diagnostics map to author input; unsupported syntax is explicit failure |
| OX-SPEC-006 | unknown / deferred | OX-REQ-006 | No descriptor or wire adapter is adopted; future adapters preserve existing owner contracts |
| OX-SPEC-007 | target boundary | OX-REQ-007 | No native effect is certified without a declared coverage boundary and trusted import contract |
| OX-SPEC-008 | target protocol | OX-REQ-008 | Predeclare trials, primary metrics, thresholds, independent oracles, exclusions, and failure retention before comparison |
| OX-SPEC-009 | current foundation | OX-REQ-009 | Markdown/role/doctrine/license records and a PowerShell foundation validator; no product runtime |

## Public interfaces and nonfunctional constraints

No language grammar, crate API, product CLI, wire schema, or compatibility promise
exists. The foundation script exits nonzero on missing required files or broken
internal links. It uses local inputs only and requires PowerShell 7 and Git.

No private audit or source corpus is redistributed. MIT covers original software
and ordinary technical documentation. There is no evidence of runtime performance,
AI productivity improvement, production adoption, or cross-platform compiler support.

## Change control

Changing a target or resolving an unknown requires the corresponding work package,
a reviewed derived spec, and trace updates. Unspecified semantics stay unknown;
they must not be silently filled by a generator or an agent.
