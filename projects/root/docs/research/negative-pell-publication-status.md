# Negative Pell Publication Status

Status: Markdown publication package ready; rendered artifact pending
Owner packet: ROOT-65

## Current Status

ROOT can now state the negative Pell period-parity theorem in its own notation
as a Markdown publication package, peer-reviewed article checked, with rendered
artifact work pending:

```text
x^2 - D y^2 = -1 has integer solutions
iff
sqrt(D) has odd full-block continued-fraction period.
```

## What Changed

- ROOT-62 assembled the theorem structurally.
- ROOT-63 mapped source custody and notation collisions.
- ROOT-64 wrote the complete-quotient appendix in ROOT notation.
- ROOT-65 rewrote the theorem as a publication-facing draft.

## Source Gate Decision

ROOT-68 kept the public-release gate open and reframed it around internal
proof completion. ROOT-70 then removed that proof gate by proving the reduced-
state return step. The checked external source is Mollin/Srinivasan, which
directly supports:

- the complete-quotient norm identity;
- period return `Q_L = 1`;
- negative Pell period-parity classification;
- indexing convention compatibility.

ROOT-71 adds the reader-facing Markdown package, citation block, attribution
posture, and proof appendix map. Direct textbook access to Mollin Corollary
5.7, Olds, or an equivalent source remains a useful cross-check target. The
remaining work is rendered artifact production and validation, not theorem
proof.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
