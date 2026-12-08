# ROOT-62 Draft: Negative Pell Theorem Assembly

## 1. The Theorem

ROOT can now assemble the negative Pell parity theorem:

```text
x^2 - D y^2 = -1 has integer solutions
iff
sqrt(D) has odd simple-continued-fraction period.
```

The convention is:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)].
```

`L` counts the full repeated block.

## 2. Odd Period to Solution

At the one-period endpoint:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

So if `L` is odd:

```text
A_(L-1)^2 - D B_(L-1)^2 = -1.
```

This endpoint convergent supplies a negative Pell seed.

## 3. Solution to Odd Period

Assume:

```text
x^2 - D y^2 = -1.
```

ROOT-59 proves that `x / y` is a convergent of `sqrt(D)`. Write:

```text
x / y = A_n / B_n.
```

ROOT-60 proves that a negative-norm convergent forces:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-61 proves that `Q_k = 1` implies:

```text
L divides k.
```

So:

```text
L divides n + 1.
```

Since `n + 1` is odd, `L` is odd.

## 4. Status

This is the first ROOT packet where the theorem is structurally assembled
rather than merely observed, table-tested, or source-targeted.

The proof still depends on complete-quotient facts that need final source
custody:

```text
convergent norm identity
reduced-state invariant
period-return Q_L = 1
```

So the correct status is:

```text
structural proof assembled
publication source custody pending
```

## 5. What Comes Next

The next best move is not another negative Pell example. It is a complete-
quotient source-custody pass that either cites standard references or writes
the missing invariant proof internally.

## Boundary

ROOT-62 does not claim final publication readiness. It makes no symbolic,
mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claim.
