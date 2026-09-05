# Prime Root Theorem Consolidation

Status: active theorem note
Owner packet: ROOT-74

## Decision

ROOT consolidates the prime-root rectangle classification as proof-complete for
private internal use.

For prime `p`, `sqrt(p)` is the diagonal of an integer-sided rectangle exactly
when:

```text
p = 2 or p == 1 mod 4
```

Equivalently:

```text
p = a^2 + b^2 for integers a,b iff p = 2 or p == 1 mod 4
```

## Proof Custody

- ROOT-22 proves prime-root irrationality.
- ROOT-23 proves the rectangle condition and `3 mod 4` obstruction.
- ROOT-27 through ROOT-30 provide the Gaussian integer machinery.
- ROOT-31 and ROOT-33 provide the Wilson route to `x^2 == -1 mod p`.
- ROOT-32 assembles the hard direction.
- ROOT-34 audits theorem status and remaining publication gates.

## What This Unlocks

ROOT can now build a proof-complete private prime-root atlas packet that shows:

- rectangle-visible prime roots: `sqrt(2)`, `sqrt(5)`, `sqrt(13)`,
  `sqrt(17)`, `sqrt(29)`, `sqrt(37)`, `sqrt(41)`, and later rows;
- non-rectangle prime roots: `sqrt(3)`, `sqrt(7)`, `sqrt(11)`, `sqrt(19)`,
  `sqrt(23)`, `sqrt(31)`, `sqrt(43)`, and later rows;
- the theorem boundary that separates rectangle visibility from general
  constructibility.

## Source Hardening

ROOT-76 attaches stable source custody to the theorem chain. ROOT-74 is now:

```text
private proof-complete; source-hardened; final public release still gated
```

## Publication Gate

Public release still requires proof-polish review, final citation formatting,
rights/licensing review for quoted or adapted material, and portfolio approval
before public visibility or publication.

## Boundary

This theorem classifies one representation of prime roots. It does not attach
symbolic or mystical meaning to prime classes and makes no biological, medical,
fertility, pregnancy, embryology, or developmental claim.
