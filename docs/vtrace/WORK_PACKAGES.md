# Work Packages

All packages: owner OXIGEN maintainer, status pending. OX-CR-01 applies.
L0/L1/L2 are defined in [CODE_RIGOR](CODE_RIGOR.md). No product command is
claimed executable until WP-001 records its package path, toolchain, and fixtures.
Future packages require revised specs and role review before implementation.

## OX-WP-001: Matched Rust maintenance tasks

- Product: runnable native tasks and trustworthy comparators for contributors.
- Parents: OX-REQ-003/008, OX-SPEC-003/008, OX-DES-01, OX-IF-002/003.
- Implementation: proposed `experiments/baselines/` plus
  `docs/research/PROTOCOL.md`; no compiler scaffold.
- Entry: foundation review settled; task source permissions checked.
- Exit: independent oracles run; direct/enhanced Rust baselines retained;
  protocol freezes repetitions, numeric thresholds, controls and stop rules.
- Verification: L0; L1 Rust minimums from CODE_RIGOR at the chosen paths;
  exact oracle/measurement commands must be committed before candidate trials.
- Validation: OX-C-04; maintainer walkthrough of task realism and all costs.
- Risk/review: OX-PF-03/04/06; verification, adoption, custody lenses.
- VTRACE-only: record baseline evidence and update trace/review; not productivity proof.

## OX-WP-002: Checked-value authoring

- Product: compare safe construction, mutation and decoding of a checked value.
- Parents: OX-REQ-001/003/005/008, matching OX-SPEC IDs, OX-DES-02, OX-IF-002/003.
- Implementation: proposed `experiments/checked-values/`; derived spec in `specs/`.
- Entry: WP-001 protocol frozen; predicate set and all entry paths specified.
- Exit: no supported-path invariant bypass; negative/differential tests and all
  trial costs retained; runtime/static distinction and native ejection documented.
- Verification: L0 and package-specific L1 compile-fail, mutation, decode and
  boundary tests; exact commands are an entry requirement before candidate code.
- Validation: L2 / OX-C-01/04 using WP-001's thresholds.
- Risk/review: OX-PF-01/03/04; semantics, verification, adoption lenses.
- VTRACE-only: map behavior and failures to evidence; record retain/narrow/stop decision.

## OX-WP-003: Consuming transition authoring

- Product: compare legal state transitions with explicit ownership on failure.
- Parents: OX-REQ-002/003/005/008, matching OX-SPEC IDs, OX-DES-03, OX-IF-002/003.
- Implementation: proposed `experiments/transitions/`; derived spec in `specs/`.
- Entry: WP-001 protocol frozen; state graph, move/failure values specified.
- Exit: independent invalid-order/reuse tests reject; failure values tested;
  native debug/ejection and all-cost comparison complete.
- Verification: L0 and L1 compile-fail/runtime tests with exact commands recorded
  before candidate implementation; validate no hidden ownership workaround.
- Validation: L2 / OX-C-02/04; semantics, verification, adoption review.
- Risk: affine ownership mistaken for exactly-once completion; OX-PF-03/04.
- VTRACE-only: record tested state coverage, limitations, and boundary decision.

## OX-WP-004: Scoped work teardown (conditional)

- Product: runtime-specific scope closure with observable child disposition.
- Parents: OX-REQ-004, OX-SPEC-004, OX-DES-04, OX-IF-003/004.
- Implementation: proposed `experiments/scoped-work/` only after runtime selection.
- Entry: explicit maintainer go decision after prior comparisons; runtime owner
  contract, cancellation/join/detach semantics, bounded test commands approved.
- Exit: normal/error/panic/blocking/detached cases have observed outcomes and
  declared timeout/failure semantics; no universal termination claim.
- Verification: L0/L1 plus independent bounded runtime teardown tests; commands
  deferred with runtime choice, so this package is not implementation-ready.
- Validation: L2 / OX-C-03/04 with runtime owner; no consumer adoption assumed.
- Risk/review: OX-PF-05; lifecycle, security, verification lenses.
- VTRACE-only: update deferred requirement/spec, trace and review before starting.

Descriptor adapters and effects (OX-REQ-006/007) need separate future packages.
They are not implicitly included in any package above.
