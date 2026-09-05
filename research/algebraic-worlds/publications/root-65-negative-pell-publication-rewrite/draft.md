# Negative Pell Period Parity

Status: publication-facing draft, final release gated
Owner: ROOT-65

## Theorem

Let `D` be a positive nonsquare integer. Write the simple continued fraction of
`sqrt(D)` in ROOT's full-block convention:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)].
```

Then:

```text
x^2 - D y^2 = -1 has integer solutions
iff
L is odd.
```

This is a theorem claim. ROOT-65 treats it as publication-facing draft status,
not final public-release status.

## Notation

ROOT uses:

```text
A_n / B_n = nth convergent of sqrt(D)
P_k, Q_k = kth complete-quotient state
L = full period length, including the closing 2a0
```

This notation follows the ROOT-64 appendix. It is chosen because external
sources overload `P`, `Q`, `p`, and `q` in different ways.

## Source Position

Bosma and Kraaikamp's Nijmegen course notes give the strongest available check
for this rewrite: they present the Pell equation through continued fractions,
show that Pell and negative-Pell solutions are found among convergents of
`sqrt(d)`, state the period form for `sqrt(d)`, and place the `+1` and `-1`
branches according to the parity of the period.

Ikenaga gives a clean lecture-note statement in ROOT's full-block period
convention. MathWorld gives formula support for the complete-quotient norm
identity, but its period-index convention requires translation. Unger supplies
a proof-route exposition and a source trail to Olds.

Olds remains the preferred final textbook target. ROOT has checked its
bibliographic metadata, but not the theorem passage directly.

## Proof Route

The proof route is carried by ROOT-64.

The key complete-quotient identity is:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

At one period endpoint:

```text
n = L - 1
Q_L = 1
```

so:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

If `L` is odd, the endpoint convergent solves:

```text
x^2 - D y^2 = -1.
```

Conversely, suppose:

```text
x^2 - D y^2 = -1.
```

ROOT-59 shows `x / y` is a convergent of `sqrt(D)`, so:

```text
x / y = A_n / B_n
```

for some `n`. The complete-quotient identity then forces:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-61 gives the return-divisibility gate:

```text
Q_k = 1 -> L divides k.
```

Therefore `L` divides the odd integer `n + 1`, so `L` is odd.

## Publication Status

ROOT can now treat the theorem as a publication-facing draft:

| Gate | Status |
|---|---|
| Theorem statement | ready in ROOT convention |
| Notation layer | ready through ROOT-64 |
| Odd-period direction | appendix-supported |
| Reverse direction | appendix-supported through ROOT-59/60/61 |
| External period-parity check | supported by Bosma/Kraaikamp and Ikenaga |
| Formula support | supported by MathWorld plus ROOT-64 derivation sketch |
| Final public release | gated by direct textbook-source check |

## Public-Release Gate

Before public release, ROOT should check a stable textbook passage for:

1. the complete-quotient norm identity;
2. period return `Q_L = 1`;
3. the period-parity classification for `x^2 - D y^2 = -1`;
4. any indexing convention mismatch.

Olds is the preferred target because Unger explicitly follows it for the
continued-fraction foundations, but ROOT may use another stable
continued-fractions text if it provides clearer access.

## Boundary

This draft is only about a mathematical theorem. It adds no symbolic,
mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claim.
