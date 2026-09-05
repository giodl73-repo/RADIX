# Square-Root Periodicity Completion

Status: source-hardened for private publication-facing use via ROOT-84
Owner packet: ROOT-83

## Decision

ROOT promotes the forward square-root periodicity theorem to internal
proof-complete status. ROOT-84 later source-hardens the theorem against
standard continued-fraction references.

## Theorem

If `D` is a positive nonsquare integer, then the simple continued fraction of
`sqrt(D)` is eventually periodic.

## Proof Spine

- Complete quotients have states `(P_k,Q_k)`.
- ROOT-70's reduced-state invariant gives:

```text
-sqrt(D) < P_k < sqrt(D)
0 < Q_k < 2 sqrt(D)
```

- For fixed `D`, only finitely many integer states can satisfy those bounds.
- `sqrt(D)` is irrational, so the continued fraction does not terminate.
- A nonterminating deterministic process in a finite state set eventually
  repeats.
- A repeated state forces the continued-fraction tail to repeat.

## Boundary

This proves only:

```text
nonsquare integer square roots -> eventually periodic continued fractions
```

The full Lagrange theorem remains source-gated:

```text
real irrational eventually periodic iff quadratic irrational
```

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
