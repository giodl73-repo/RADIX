# OXIGEN Invariants

## OX-I-01: Validated Values Cannot Bypass Their Predicate

**Status:** OPEN
**Claim:** A future checked value can only be constructed or mutated through
paths preserving its declared predicate, including deserialization.
**Why it matters:** A checked name with unchecked construction misleads callers.
**Enforcement:** Planned adversarial construction, mutation, and decoding tests.
**Test required:** OX-WP-002; OX-REQ-001. No implementation evidence exists.

## OX-I-02: Native Semantics And Costs Stay Explicit

**Status:** OPEN
**Claim:** Future lowering preserves declared ownership, failure behavior,
allocation choices, and covered native semantics.
**Why it matters:** Hidden clones, reference counting, or unchecked imports can
make a simpler source program materially different.
**Enforcement:** Planned compile-fail, differential, allocation, and native tests.
**Test required:** OX-WP-002 and OX-WP-003; OX-REQ-003.

## OX-I-03: Lifecycle Claims Require Observed Teardown

**Status:** OPEN
**Claim:** A future scoped-task guarantee requires actual child termination or
an explicit failure outcome before reporting closure.
**Why it matters:** Cancellation requests can leave detached work alive.
**Enforcement:** Planned bounded teardown tests with independent resource probes.
**Test required:** OX-WP-004; OX-REQ-004.
