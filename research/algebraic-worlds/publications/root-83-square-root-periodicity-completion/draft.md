# Square-Root Periodicity Completion

Status: source-hardened for private publication-facing use via ROOT-84
Owner: ROOT-83

## Result

Let `D` be a positive nonsquare integer. Then the simple continued fraction
for `sqrt(D)` is eventually periodic.

ROOT-83 completes the finite-state proof route opened by ROOT-43. ROOT-84
later source-hardens the theorem against standard continued-fraction
references.

## Setup

Let:

```text
r = sqrt(D)
a0 = floor(r)
```

The complete quotients have the form:

```text
alpha_k = (r + P_k) / Q_k
```

where `P_k` is an integer and `Q_k` is a positive integer. The recurrence is:

```text
a_k = floor(alpha_k)
P_(k+1) = a_k Q_k - P_k
Q_(k+1) = (D - P_(k+1)^2) / Q_k
```

Then:

```text
alpha_(k+1) = 1 / (alpha_k - a_k)
            = (r + P_(k+1)) / Q_(k+1)
```

This is the same complete-quotient state machine used in the negative Pell
proof packets.

## Reduced States

For `k >= 1`, ROOT-70 proved the reduced-state invariant:

```text
alpha_k > 1
-1 < alpha'_k < 0
```

where the conjugate is:

```text
alpha'_k = (P_k - r) / Q_k
```

Because `Q_k > 0`, the conjugate condition gives:

```text
0 < r - P_k < Q_k
```

So:

```text
P_k < r
```

The condition `alpha_k > 1` gives:

```text
r + P_k > Q_k
```

Since `Q_k > 0`, this implies:

```text
r + P_k > 0
```

and therefore:

```text
P_k > -r
```

Combining the two inequalities:

```text
-r < P_k < r
```

Also:

```text
0 < Q_k < r + P_k < 2r
```

Therefore every reduced state satisfies:

```text
-r < P_k < r
0 < Q_k < 2r
```

For fixed `D`, there are only finitely many integer pairs `(P_k,Q_k)` that can
satisfy these bounds.

## Nontermination

The continued fraction of a rational number terminates. If the continued
fraction for `sqrt(D)` terminated, then `sqrt(D)` would be rational.

But `D` is a nonsquare integer. If:

```text
sqrt(D) = m / n
```

in lowest terms with positive integers `m,n`, then:

```text
m^2 = D n^2
```

Since `m/n` is in lowest terms, `gcd(m,n) = 1`. The equation says `n^2`
divides `m^2`, so `n = 1`. Then `D = m^2`, contradicting that `D` is not a
square. Hence `sqrt(D)` is irrational, and the continued fraction does not
terminate.

## Periodic Tail

For `k >= 1`, the algorithm produces a nonterminating sequence of reduced
states:

```text
(P_k,Q_k)
```

The sequence is infinite, but the set of possible reduced states is finite.
Therefore two states repeat:

```text
(P_i,Q_i) = (P_j,Q_j)
```

with:

```text
1 <= i < j
```

The recurrence is deterministic. Starting from the same state gives the same
next partial quotient and the same next state. Thus:

```text
a_i, a_(i+1), ...
```

repeats with period `j - i`.

Therefore:

```text
sqrt(D) has an eventually periodic continued fraction.
```

## ROOT Boundary

This proves the square-root forward direction ROOT needs:

```text
nonsquare integer square roots -> eventually periodic continued fractions
```

It does not prove the reverse direction:

```text
eventually periodic continued fraction -> quadratic irrational
```

It also does not prove the broader direction for every quadratic irrational.
Those remain future proof or source-hardening work under ROOT-42.

## Boundary

This proof makes no symbolic, mystical, biological, medical, fertility,
pregnancy, embryology, or developmental claim.
