# Square-Root Periodicity Source Hardening

Status: source-hardened for private publication-facing use
Owner: ROOT-84

## Decision

ROOT-84 source-hardens the ROOT-83 square-root periodicity proof.

The hardened claim is:

```text
If D is a positive nonsquare integer, then sqrt(D) has an eventually periodic
continued fraction.
```

ROOT-84 does not claim the full Lagrange `iff` theorem as a ROOT-proved result.
It records sources that support the theorem context and the finite-state proof
idea.

## Hardened Layers

| Layer | ROOT use | Source outcome |
|---|---|---|
| Periodic continued-fraction definition | clarify what "eventually periodic" means | checked in Cornell |
| Lagrange theorem frame | locate ROOT-83 inside the standard theorem | checked in Ikenaga and Cornell |
| Quadratic irrational standard form | compare ROOT complete quotients to `(m + sqrt(d))/s` notation | checked in Ikenaga |
| Finite-state proof idea | finitely many state pairs force repetition | checked in Ikenaga |
| Square-root periodic form | `sqrt(d)` has a repeated block ending in `2a0` | checked in Nimbran/Levrie |

## Main Source Fit

Ikenaga's notes align most directly with ROOT-83. They set up quadratic
irrationals in a standard integer form, define the continued-fraction
algorithm for that form, show the state values become finite in number, and
conclude that repeated states force a periodic continued fraction.

## Cross-Checks

Cornell's notes give a compact classroom reference for periodic continued
fractions and the theorem that quadratic surds have periodic continued
fractions.

Nimbran and Levrie's Journal of Integer Sequences paper gives contemporary
context for square-root continued fractions and records the standard repeated
form of the period for `sqrt(d)`.

## Updated ROOT-83 Posture

Before ROOT-84:

```text
private proof-complete; source hardening needed
```

After ROOT-84:

```text
private proof-complete; source-hardened; final public release still gated
```

The next useful move is a private continued-fraction comparison sheet for
`sqrt(2)`, `sqrt(3)`, and `sqrt(5)` that distinguishes examples from the
general theorem.

## Boundary

This source-hardening pass adds no symbolic, mystical, biological, medical,
fertility, pregnancy, embryology, or developmental claim.
