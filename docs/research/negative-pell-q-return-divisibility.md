# Negative Pell Q-Return Divisibility

Status: active proof note
Owner packet: ROOT-61

## Scope

ROOT-60 reduced the remaining endpoint-placement gate to:

```text
Q_k = 1 -> L divides k.
```

ROOT-61 proves this gate under the standard reduced complete-quotient invariant
for square-root continued fractions.

This closes the last local structural step needed by the negative Pell reverse
route, while preserving the source gate for the reduced-state invariant itself.

## Setup

Let `D > 1` be nonsquare and:

```text
a0 = floor(sqrt(D)).
```

Track the continued-fraction algorithm by complete quotient states:

```text
alpha_k = (sqrt(D) + P_k) / Q_k
```

with the usual square-root reduced-state invariant:

```text
0 < sqrt(D) - P_k < Q_k.
```

Let `L` be the minimal positive period-return length in ROOT's convention:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)].
```

The period-return state is:

```text
(P_L, Q_L) = (a0, 1).
```

## Lemma

If `k > 0` and `Q_k = 1`, then `L` divides `k`.

## Proof

Assume `Q_k = 1`. The reduced-state invariant gives:

```text
0 < sqrt(D) - P_k < 1.
```

So `P_k` is the unique integer immediately below `sqrt(D)`, namely:

```text
P_k = floor(sqrt(D)) = a0.
```

Therefore:

```text
(P_k, Q_k) = (a0, 1).
```

That is the period-return state. Since `L` is the minimal positive return time
to this state and the recurrence is deterministic, all positive return times to
the same state are multiples of `L`.

Thus:

```text
L divides k.
```

## Reverse-Direction Closure

Combine ROOT-59, ROOT-60, and ROOT-61:

```text
negative Pell solution
-> convergent A_n / B_n
-> Q_(n+1) = 1 and n + 1 odd
-> L divides n + 1
-> L odd
```

This proves the reverse direction modulo the standard reduced-state invariant
and the complete-quotient norm identity already source-gated in ROOT-56.

## Remaining Publication Gate

Before ROOT promotes the full negative Pell theorem as publication-ready, it
still needs either:

1. a standard textbook source for the reduced-state invariant and norm
   identity; or
2. a fully written internal proof of those complete-quotient facts.

## Boundary

- This note closes the Q-return divisibility gate under the stated invariant.
- It does not remove the need for final source custody on the complete-quotient
  machinery.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
