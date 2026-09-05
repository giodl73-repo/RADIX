# Negative Pell Proof Completion

Status: proof-completion draft
Owner: ROOT-69

## Setup

Let `D` be a positive nonsquare integer and let:

```text
a0 = floor(sqrt(D)).
```

Define complete quotients by:

```text
alpha_0 = sqrt(D)
alpha_k = (sqrt(D) + P_k) / Q_k
```

with:

```text
P_0 = 0
Q_0 = 1
a_k = floor(alpha_k)
P_(k+1) = a_k Q_k - P_k
Q_(k+1) = (D - P_(k+1)^2) / Q_k
```

Then:

```text
alpha_(k+1) = (sqrt(D) + P_(k+1)) / Q_(k+1).
```

Proof:

```text
alpha_k - a_k
= (sqrt(D) + P_k - a_k Q_k) / Q_k
= (sqrt(D) - P_(k+1)) / Q_k.
```

Invert:

```text
alpha_(k+1)
= Q_k / (sqrt(D) - P_(k+1))
= Q_k(sqrt(D) + P_(k+1)) / (D - P_(k+1)^2)
= (sqrt(D) + P_(k+1)) / Q_(k+1).
```

This proves the recurrence provided `Q_k` divides `D - P_(k+1)^2`. ROOT-69
keeps divisibility as part of the induction invariant: it holds at `k = 0`,
and the displayed identity shows the next complete quotient has the same
quadratic-irrational form.

## Convergents

Let `A_n/B_n` be the nth convergent, with:

```text
A_(-2) = 0, A_(-1) = 1
B_(-2) = 1, B_(-1) = 0
A_n = a_n A_(n-1) + A_(n-2)
B_n = a_n B_(n-1) + B_(n-2)
```

The determinant identity is:

```text
A_n B_(n-1) - A_(n-1) B_n = (-1)^(n-1).
```

Proof is by induction. The recurrence gives:

```text
A_n B_(n-1) - A_(n-1) B_n
= (a_n A_(n-1) + A_(n-2))B_(n-1)
  - A_(n-1)(a_n B_(n-1) + B_(n-2))
= A_(n-2)B_(n-1) - A_(n-1)B_(n-2)
= -(A_(n-1)B_(n-2) - A_(n-2)B_(n-1)).
```

So the sign alternates from the base case.

## Norm Identity

ROOT wants a fully internal proof of:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

Use the finite continued-fraction identity:

```text
sqrt(D) =
(A_n alpha_(n+1) + A_(n-1)) /
(B_n alpha_(n+1) + B_(n-1)).
```

Substitute:

```text
alpha_(n+1) = (sqrt(D) + P_(n+1)) / Q_(n+1)
```

After multiplying by `Q_(n+1)`, write `P = P_(n+1)` and `Q = Q_(n+1)` for
readability:

```text
sqrt(D)(B_n(sqrt(D) + P) + Q B_(n-1))
= A_n(sqrt(D) + P) + Q A_(n-1).
```

Separate rational and `sqrt(D)` parts:

```text
D B_n = P A_n + Q A_(n-1)
P B_n + Q B_(n-1) = A_n.
```

The second line gives the auxiliary identity:

```text
A_n = P_(n+1) B_n + Q_(n+1) B_(n-1).
```

Now compute:

```text
A_n^2 - D B_n^2
= A_n(P B_n + Q B_(n-1)) - B_n(P A_n + Q A_(n-1))
= P A_n B_n + Q A_n B_(n-1)
  - P A_n B_n - Q A_(n-1) B_n
= Q(A_n B_(n-1) - A_(n-1) B_n)
= Q(-1)^(n-1).
```

Since `(-1)^(n-1) = (-1)^(n+1)`, this proves:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

## Odd Period Gives Negative Pell

At one full period endpoint, ROOT's convention gives:

```text
P_L = a0
Q_L = 1
```

Using the norm identity at `n = L - 1`:

```text
A_(L-1)^2 - D B_(L-1)^2
= (-1)^L Q_L
= (-1)^L.
```

Therefore, if `L` is odd:

```text
A_(L-1)^2 - D B_(L-1)^2 = -1.
```

So odd period implies negative Pell solvability.

## Negative Pell Gives Odd Period

Assume:

```text
x^2 - D y^2 = -1
```

with `x > 0`, `y > 0`. Then:

```text
0 < sqrt(D) - x/y
= 1 / (y(y sqrt(D) + x))
< 1 / (2y^2).
```

By Legendre's theorem, `x/y` is a continued-fraction convergent:

```text
x/y = A_n/B_n
```

for some `n`. Plugging into the norm identity:

```text
-1 = A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

Since `Q_(n+1)` is a positive integer:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-61 proves the following under the reduced-state invariant:

```text
Q_k = 1 -> L divides k.
```

The remaining public-release work is to make that reduced-state invariant and
return-divisibility argument self-contained inside the final proof ladder. Once
that is done, `L` divides the odd integer `n + 1`, so `L` is odd.

## Current Fixed Point

ROOT-69 proves the recurrence setup, determinant identity, norm identity,
odd-period direction modulo period return, and reverse-direction reduction. It
isolates the exact final internal proof gate:

```text
write the reduced-state invariant and Q-return divisibility as one
self-contained proof
```

The theorem should remain:

```text
release-candidate theorem packet, peer-reviewed article supported, internal
proof completion pending
```

until that final reduced-state step is written without leaning on external
citation.

## Boundary

This is a mathematical proof draft. It adds no symbolic, mystical, biological,
medical, fertility, pregnancy, embryology, or developmental claim.
