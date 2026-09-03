# Negative Pell Q-Return Gate

Status: active proof-route note
Owner packet: ROOT-60

## Scope

ROOT-59 closed the convergent gate:

```text
negative Pell solution -> convergent of sqrt(D)
```

ROOT-60 sharpens the remaining endpoint gate. It proves that a negative-norm
convergent forces a complete-quotient denominator return:

```text
Q_(n+1) = 1
```

and reduces the remaining parity proof to a single return-divisibility lemma.

## Setup

Let:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

with ROOT's convention that `L` is the full period length.

Let `A_n / B_n` be a convergent of `sqrt(D)`. ROOT-56 recorded the complete-
quotient norm identity:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

## Q-Return Lemma

If a convergent solves negative Pell:

```text
A_n^2 - D B_n^2 = -1
```

then:

```text
Q_(n+1) = 1
```

and:

```text
n + 1 is odd.
```

Proof: compare the two displayed equations. Since `Q_(n+1)` is positive,
the only way:

```text
(-1)^(n+1) Q_(n+1) = -1
```

can hold is:

```text
Q_(n+1) = 1
(-1)^(n+1) = -1
```

so `n + 1` is odd.

## Remaining Return-Divisibility Gate

The full endpoint-placement proof now needs the following lemma:

```text
Q_k = 1 for a square-root complete quotient
only when k is a period-return index.
```

In ROOT's period convention, this means:

```text
Q_k = 1 -> L divides k.
```

If that lemma is proved or sourced, the reverse direction closes:

```text
negative Pell solution
-> convergent A_n / B_n
-> Q_(n+1) = 1 and n + 1 odd
-> L divides n + 1
-> L odd
```

The last step is elementary: a divisor of an odd integer is odd.

## What This Changes

The endpoint gate is no longer broad. It is now one exact lemma:

```text
Q-return divisibility
```

ROOT does not need a vague appeal to period endpoints. It needs a proof that
`Q = 1` marks period return for the square-root complete quotient cycle.

## Boundary

- This note does not prove `Q_k = 1 -> L divides k`.
- It does not close the full negative Pell parity theorem.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
