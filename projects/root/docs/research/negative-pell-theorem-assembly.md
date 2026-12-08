# Negative Pell Theorem Assembly

Status: structural proof assembled, publication source custody pending
Owner packet: ROOT-62

## Scope

ROOT-62 assembles the negative Pell period-parity theorem from the prior proof
packets.

The theorem target is:

```text
x^2 - D y^2 = -1 has integer solutions
iff
sqrt(D) has odd simple-continued-fraction period.
```

ROOT's period convention is:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

where `L` is the full repeated-block length.

## Required Complete-Quotient Assumptions

The assembly depends on standard complete-quotient facts already named in
ROOT-56 and ROOT-61:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
0 < sqrt(D) - P_k < Q_k
Q_L = 1 at the period return
```

These are standard continued-fraction facts, but ROOT still needs final source
custody or a full internal appendix for publication.

## Direction 1: Odd Period Gives Negative Pell

At the one-period endpoint, put:

```text
n = L - 1
```

into the norm identity:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

This gives:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L Q_L.
```

At period return:

```text
Q_L = 1.
```

Therefore:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

If `L` is odd, the endpoint convergent solves:

```text
x^2 - D y^2 = -1.
```

This is the seed-producing direction.

## Direction 2: Negative Pell Gives Odd Period

Assume a positive integer solution:

```text
x^2 - D y^2 = -1.
```

ROOT-59 proves `x / y` is a continued-fraction convergent of `sqrt(D)`, so for
some `n`:

```text
x / y = A_n / B_n.
```

ROOT-60 compares the negative norm with the complete-quotient norm identity and
gets:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-61 proves, under the reduced-state invariant, that:

```text
Q_k = 1 -> L divides k.
```

Apply this with `k = n + 1`:

```text
L divides n + 1.
```

Since `n + 1` is odd, every divisor of `n + 1` is odd. Therefore:

```text
L is odd.
```

This is the reverse direction.

## Status Ledger

| Link | Source packet | Status |
|---|---|---|
| Continued-fraction norm identity | ROOT-56 | source-backed scaffold |
| Odd endpoint sign | ROOT-52, ROOT-56 | structurally proved from norm identity and `Q_L = 1` |
| Negative solution is a convergent | ROOT-59 | proof note, Legendre-cited |
| Negative-norm convergent forces `Q_(n+1) = 1` | ROOT-60 | proof note |
| `Q_k = 1 -> L divides k` | ROOT-61 | conditional proof note |
| Full iff theorem | ROOT-62 | structurally assembled, publication source custody pending |

## What ROOT Has Learned

The theorem is no longer just a pattern from tables. It has a mechanism:

```text
continued fractions create convergents
complete quotients attach Q-values to their norms
period return makes Q equal 1
negative norm forces an odd return index
return divisibility forces the period length to be odd
```

This is the deep structure behind the small examples.

## Publication Gate

Before publication, ROOT should run one more complete-quotient custody pass:

1. cite or prove the norm identity;
2. cite or prove the reduced-state invariant;
3. cite or prove `Q_L = 1` at period return;
4. align every index convention with ROOT's `L`;
5. decide whether the final theorem lives in ROOT-48 or this assembly packet.

## Boundary

- This note assembles a structural proof, not a fully source-ready publication.
- It does not assign symbolic, mystical, biological, medical, fertility,
  pregnancy, embryology, or developmental meaning to parity or solvability.
