# Prime Root Publication Polish

Status: private publication-facing theorem note
Owner: ROOT-77

## Decision

ROOT can now treat the prime-root rectangle classification as a private
publication-facing theorem note.

It remains gated for public release.

## Polished Theorem Statement

Let `p` be prime. Then `sqrt(p)` is the diagonal length of a rectangle with
integer side lengths if and only if:

```text
p = 2 or p == 1 mod 4
```

Equivalently, prime `p` can be written as:

```text
p = a^2 + b^2
```

with integers `a,b` if and only if `p = 2` or `p == 1 mod 4`.

## Publication-Facing Proof Summary

Pythagoras turns the geometric question into arithmetic. A rectangle with
integer side lengths `a,b` has diagonal `sqrt(a^2 + b^2)`, so `sqrt(p)` is an
integer-rectangle diagonal exactly when `p = a^2 + b^2`.

The special case `p = 2` is visible in the unit square:

```text
2 = 1^2 + 1^2
```

For odd primes, the obstruction is modulo `4`. Squares are congruent only to
`0` or `1` modulo `4`. If an odd prime is a sum of two squares, the two
squares cannot both be odd, because their sum would be `2 mod 4`; and they
cannot both be even, because the prime would be divisible by `4`. Therefore
one square contributes `0 mod 4` and the other contributes `1 mod 4`, so the
prime must be `1 mod 4`.

The converse uses the Gaussian integers. When `p == 1 mod 4`, Wilson's theorem
gives a square root of `-1` modulo `p`. Thus, for some `x`:

```text
x^2 + 1 == 0 mod p
```

In `Z[i]`, this means `p` divides:

```text
(x + i)(x - i)
```

but `p` divides neither factor. In the Gaussian integers, Euclidean division
gives unique factorization, so `p` cannot remain prime there. A nontrivial
Gaussian factor of `p` has norm `p`, and a Gaussian norm has the form:

```text
N(a + bi) = a^2 + b^2
```

Therefore `p = a^2 + b^2`.

## Citation Posture

ROOT's proof route is now source-hardened:

- Conrad's Gaussian integers notes support norm, divisibility, Euclidean
  division, unique factorization, and the two-square classification.
- Conrad's modular note supports Wilson's theorem and the `-1 mod p` bridge.
- MIT OCW Lecture 14 cross-checks the Gaussian-prime classification.
- Dudley's Wilson chapter provides formal bibliographic support for Wilson's
  theorem.

## Status

Current label:

```text
private publication-facing theorem note; final public release still gated
```

This note can feed a private buyer-facing sample or a later public artifact.
Public release still needs final citation formatting, rights/licensing review,
and portfolio visibility approval.

## Boundary

This note classifies a geometric representation. It does not rank primes or
attach symbolic, mystical, biological, medical, fertility, pregnancy,
embryology, or developmental meaning to residue classes.
