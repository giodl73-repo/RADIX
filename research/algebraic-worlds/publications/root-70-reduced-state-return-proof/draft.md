# Reduced-State Return Proof

Status: proof draft
Owner: ROOT-70

## Setup

Let `D` be a positive nonsquare integer and set:

```text
r = sqrt(D)
a0 = floor(r)
```

ROOT writes complete quotients as:

```text
alpha_k = (r + P_k) / Q_k
```

with integer `P_k`, positive integer `Q_k`, and recurrence:

```text
a_k = floor(alpha_k)
P_(k+1) = a_k Q_k - P_k
Q_(k+1) = (D - P_(k+1)^2) / Q_k
```

The conjugate of `alpha_k` is:

```text
alpha'_k = (P_k - r) / Q_k.
```

## Reduced State

Call `alpha_k` reduced when:

```text
alpha_k > 1
-1 < alpha'_k < 0
```

In ROOT's `P,Q` notation, the conjugate condition is exactly:

```text
0 < r - P_k < Q_k.
```

This is the reduced-state invariant ROOT-61 used conditionally.

## Base Reduced State

After the integer part `a0`, the first complete quotient is:

```text
alpha_1 = 1 / (r - a0).
```

Rationalizing:

```text
alpha_1 = (r + a0) / (D - a0^2).
```

So:

```text
P_1 = a0
Q_1 = D - a0^2.
```

Because `D` is not a square:

```text
0 < r - a0 < 1.
```

Thus `alpha_1 > 1`. Its conjugate is:

```text
alpha'_1 = 1 / (-r - a0).
```

Since `r + a0 > 1`, this gives:

```text
-1 < alpha'_1 < 0.
```

Therefore `alpha_1` is reduced.

## Reduced States Stay Reduced

Assume `alpha_k` is reduced and let:

```text
a_k = floor(alpha_k)
alpha_(k+1) = 1 / (alpha_k - a_k).
```

Since `alpha_k > 1`, we have `a_k >= 1`. Since `a_k` is the floor:

```text
0 < alpha_k - a_k < 1
```

because `alpha_k` is irrational. Therefore:

```text
alpha_(k+1) > 1.
```

For the conjugate:

```text
alpha'_(k+1) = 1 / (alpha'_k - a_k).
```

The reduced hypothesis says:

```text
-1 < alpha'_k < 0.
```

Subtracting `a_k >= 1` gives:

```text
-(a_k + 1) < alpha'_k - a_k < -a_k.
```

Taking reciprocals reverses the order because the interval is negative:

```text
-1/a_k < alpha'_(k+1) < -1/(a_k + 1).
```

Since `a_k >= 1`, this interval lies inside:

```text
(-1, 0).
```

So:

```text
-1 < alpha'_(k+1) < 0.
```

Thus reduced states stay reduced. By induction, every `alpha_k` for `k >= 1`
is reduced.

## Q Equals One Forces the Return State

Assume `k >= 1` and:

```text
Q_k = 1.
```

The reduced-state invariant gives:

```text
0 < r - P_k < 1.
```

Since `P_k` is an integer, this means `P_k` is the unique integer immediately
below `r`:

```text
P_k = floor(r) = a0.
```

Therefore:

```text
(P_k,Q_k) = (a0,1).
```

This is the square-root period-return state in ROOT notation.

## Return Divisibility

The state:

```text
(P_k,Q_k) = (a0,1)
```

has complete quotient:

```text
alpha_k = r + a0
```

and therefore:

```text
a_k = floor(r + a0) = 2a0.
```

So this is exactly the closing state of the square-root period in ROOT's
full-block convention. Equivalently, define `L` as the least positive index
with:

```text
(P_L,Q_L) = (a0,1).
```

This is ROOT's full repeated-block period:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)].
```

The recurrence from `(P_k,Q_k)` to `(P_(k+1),Q_(k+1))` is deterministic. In
the periodic square-root state cycle, returning to `(a0,1)` means returning to
the closing position of the block. Since `L` is the least positive closing
return in ROOT's convention, any later closing return is an integer number of
full blocks later. Thus all positive indices with state `(a0,1)` are multiples
of `L`.

But `Q_k = 1` forces `(P_k,Q_k) = (a0,1)`. Therefore:

```text
Q_k = 1 -> L divides k.
```

## Negative Pell Reverse Direction

ROOT-69 already reduced the reverse direction to:

```text
negative Pell solution
-> convergent A_n/B_n
-> Q_(n+1) = 1 and n + 1 odd.
```

ROOT-70 now supplies:

```text
Q_(n+1) = 1 -> L divides n + 1.
```

Since `n + 1` is odd, every divisor of `n + 1` is odd. Hence:

```text
L is odd.
```

This completes the reverse direction.

## Proof Status

ROOT now has a self-contained proof ladder for the negative Pell
period-parity theorem, modulo final editorial packaging and citation
attribution.

ROOT-65 can move from:

```text
release-candidate theorem packet, peer-reviewed article supported, internal
proof completion pending
```

to:

```text
proof-complete theorem packet, peer-reviewed article checked, publication
packaging pending
```

ROOT-71 later packages the theorem as a Markdown publication source, leaving
only rendered artifact work pending.

## Boundary

This is a mathematical proof draft. It adds no symbolic, mystical, biological,
medical, fertility, pregnancy, embryology, or developmental claim.
