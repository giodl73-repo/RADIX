# OXIGEN Principles

## OX-P-01: Earn New Syntax

**Decision rule:** Prefer ordinary Rust or focused libraries unless matched
maintenance evidence justifies an additional language.
**Evidence:** docs/research/FOUNDING_DECISIONS.md; PRODUCT_PLAN.md.

## OX-P-02: Name The Actual Guarantee

**Decision rule:** State whether a property is metadata, runtime validation,
compile-time rejection, or an external authority decision.
**Evidence:** docs/vtrace/REQUIREMENTS.md.

## OX-P-03: Preserve Independent Counterevidence

**Decision rule:** Retain failed tasks and independent oracles; a generated test
cannot alone certify its generator.
**Evidence:** docs/vtrace/DESIGN.md.
