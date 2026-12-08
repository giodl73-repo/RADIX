# Negative Pell Proof Completion

Status: superseded proof-completion note
Owner packet: ROOT-69

## Decision

ROOT-69 proved most of the negative Pell period-parity theorem internally and
isolated one reduced-state step:

```text
write the reduced-state invariant and Q-return divisibility as one
self-contained proof
```

## Proven or Reduced

- Complete-quotient recurrence: proved by reciprocal/rationalization.
- Convergent determinant identity: proved by induction.
- Complete-quotient norm identity: proved by coefficient comparison and the
  determinant identity.
- Odd-period direction: reduced to period return `Q_L = 1`.
- Reverse direction: reduced through Legendre's theorem and the norm identity
  to `Q_(n+1) = 1` at an odd index.

## ROOT-70 Update

ROOT-70 proves the reduced-state invariant for square-root complete quotients
and proves that `Q_k = 1` is a true period-return position in ROOT's full-block
convention. A negative Pell solution therefore forces `L` to divide an odd
integer, hence `L` is odd.

## Status Label

ROOT-65 remains:

```text
Markdown publication package ready; rendered artifact pending
```

ROOT-71 adds that Markdown publication package.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
