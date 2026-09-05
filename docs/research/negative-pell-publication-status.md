# Negative Pell Publication Status

Status: release-candidate theorem packet, peer-reviewed article supported, internal proof completion pending
Owner packet: ROOT-65

## Current Status

ROOT can now state the negative Pell period-parity theorem in its own notation
as a release-candidate theorem packet, peer-reviewed article supported, with
internal proof completion pending:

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

ROOT-68 keeps the public-release gate open and reframes it. The previous
direct-textbook gate is replaced by an internal proof-completion gate. The
checked external source is Mollin/Srinivasan, which directly supports:

- the complete-quotient norm identity;
- period return `Q_L = 1`;
- negative Pell period-parity classification;
- indexing convention compatibility.

Direct textbook access to Mollin Corollary 5.7, Olds, or an equivalent source
remains a useful cross-check target. The main release blocker is now a
self-contained ROOT-native proof.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
