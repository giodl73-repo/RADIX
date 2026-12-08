# Complete-Quotient Theorem Appendix

Status: draft theorem-support appendix
Owner: ROOT-64

## Scope

This appendix writes the negative Pell period-parity route in ROOT notation.
It does not add examples and does not make ROOT public-ready by itself.

The theorem target is:

```text
x^2 - D y^2 = -1 has integer solutions
iff
sqrt(D) has odd simple-continued-fraction period.
```

Assume throughout that `D` is a positive nonsquare integer and:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

where `L` is ROOT's full repeated-block period length.

## ROOT Notation

Convergents are:

```text
A_n / B_n = [a0; a1, ..., a_n]
```

with:

```text
A_(-2) = 0, A_(-1) = 1
B_(-2) = 1, B_(-1) = 0
A_n = a_n A_(n-1) + A_(n-2)
B_n = a_n B_(n-1) + B_(n-2)
```

Complete quotients are written:

```text
alpha_k = (sqrt(D) + P_k) / Q_k
```

with the square-root algorithm choosing integer `P_k`, positive integer `Q_k`,
and integer partial quotient `a_k`.

ROOT reserves:

```text
A_n, B_n = convergent numerator and denominator
P_k, Q_k = complete-quotient state
```

This prevents the source-letter collision named in ROOT-63.

## Lemma 1: Determinant Sign

For every `n >= 0`:

```text
A_n B_(n-1) - A_(n-1) B_n = (-1)^(n-1)
```

This is the standard continued-fraction determinant identity. It follows by
induction from the convergent recurrence. It controls the alternating sign in
later norm identities.

## Lemma 2: Complete-Quotient Norm Identity

For every `n >= 0`:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

Source posture: ROOT-63 maps this identity to MathWorld's Pell-equation formula
after translating MathWorld `p_n/q_n` to ROOT `A_n/B_n`.

Internal derivation sketch:

1. Write `sqrt(D)` as the fractional-linear expression determined by the nth
   convergent and the next complete quotient:

```text
sqrt(D) = (A_n alpha_(n+1) + A_(n-1))
          /
          (B_n alpha_(n+1) + B_(n-1)).
```

2. Substitute `alpha_(n+1) = (sqrt(D) + P_(n+1)) / Q_(n+1)`.
3. Clear denominators and compare rational and `sqrt(D)` parts.
4. Use Lemma 1 to isolate the remaining denominator state.

The result is the norm identity above. ROOT treats the formula as source-backed
and appendix-derived, but the detailed algebra should still be checked against
a stable textbook before public release.

## Lemma 3: Period Endpoint Return

At the full period return:

```text
Q_L = 1
```

and the endpoint convergent is:

```text
A_(L-1) / B_(L-1).
```

Source posture: ROOT-63 maps this period-return convention to Ikenaga and
Unger, with MathWorld requiring an index translation.

## Odd Period Gives Negative Pell

Apply Lemma 2 with:

```text
n = L - 1.
```

Then:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L Q_L.
```

By Lemma 3, `Q_L = 1`, so:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

If `L` is odd:

```text
A_(L-1)^2 - D B_(L-1)^2 = -1.
```

So the endpoint convergent gives an integer solution to:

```text
x^2 - D y^2 = -1.
```

This proves the seed-producing direction.

## Negative Pell Gives Odd Period

Assume:

```text
x^2 - D y^2 = -1
```

with positive integers `x`, `y`.

ROOT-59 proves that `x / y` is a continued-fraction convergent of `sqrt(D)`, so
there is an `n` with:

```text
x / y = A_n / B_n.
```

Using Lemma 2:

```text
-1 = A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

Since `Q_(n+1)` is a positive integer:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-61 proves the return-divisibility gate:

```text
Q_k = 1 -> L divides k.
```

Apply it to `k = n + 1`:

```text
L divides n + 1.
```

Because `n + 1` is odd, every positive divisor of `n + 1` is odd. Therefore:

```text
L is odd.
```

This proves the reverse direction, conditional on the ROOT-59 and ROOT-61 gates
already recorded in the prior packets.

## Appendix Status

ROOT-64 moves the theorem route forward:

| Item | Prior status | ROOT-64 status |
|---|---|---|
| Notation collision | open source-custody hazard | resolved by ROOT notation |
| Odd-period direction | structural assembly | appendix proof route |
| Reverse direction | structural assembly using ROOT-59/60/61 | appendix proof route |
| Complete-quotient norm identity | source-backed formula debt | stated with derivation sketch |
| Public release readiness | pending | still pending textbook check |

## Remaining Caution

ROOT-64 is strong enough to support a later theorem rewrite. It is not yet a
public proof package because the complete algebra behind Lemma 2 and the
period-return source for Lemma 3 still need a stable textbook check.

## Boundary

This appendix is mathematical theorem support only. It adds no symbolic,
mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claim.
