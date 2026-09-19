# ROOT-93: Exact orbit representatives for norm equations in Z[phi]

Status: private, internally proof-complete; not approved for external release
Claim class: mathematical theorem and exact algorithm

## Setting and statement

Put `phi=(1+sqrt(5))/2`, `O=Z[phi]`, and

```text
Q(a,b)=N(a+b phi)=a²+ab-b²,
epsilon=phi²=1+phi>1,       N(epsilon)=1.         (1)
```

ROOT-92 proves that the entire norm-one unit group is
`U_1={±epsilon^n:n in Z}`. For an integer `M`, let
`S_M={a+b phi in O:Q(a,b)=M}`. ROOT-89 shows that `U_1` acts on `S_M`.

**Theorem.** If `M!=0` and `m=|M|`, define the finite seed set

```text
R_M={a+b phi in S_M : m <= a+b phi < m epsilon}
```

using the positive real embedding. Each `U_1`-orbit in `S_M` meets
`R_M` exactly once. The set can be found by the finite integer search
below. In particular, `R_M` is empty exactly when `S_M` is empty, and
its cardinality is the number of norm-one unit orbits at norm `M`.

## Existence and uniqueness of the reduced representative

Let `z` be in `S_M`. Since `M!=0`, `z!=0`; choose the unique sign
`s∈{±1}` for which `w=s z>0`. Because `epsilon>1`, there is a unique
integer `n` satisfying

```text
m epsilon^n <= w < m epsilon^(n+1).              (2)
```

Then `r=w epsilon^(-n)` is in `O`, has norm `M`, and lies in
`[m,m epsilon)`. Both `s` and `epsilon^(-n)` are norm-one units.
Thus every orbit meets `R_M`.

If `r_1,r_2` in `R_M` lie in one orbit, ROOT-92 gives
`r_2=±r_1 epsilon^k`. Both are positive, so the sign is plus. But two
numbers in `[m,m epsilon)` cannot differ by a nonzero integral power
of `epsilon`: for `k>=1`, `r_2>=m epsilon`, and for `k<=-1`,
`r_2<m`. Therefore `k=0` and `r_1=r_2`. The half-open endpoints matter:
the upper endpoint is assigned to the next interval, not duplicated.

## Finite and exact seed search

For `r=a+b phi` in `R_M`, its conjugate `r'` satisfies
`|r'|=m/r<=1`. Since `r-r'=b sqrt(5)`, the triangle inequality and
`epsilon<3` give

```text
|b| sqrt(5) <= r+|r'| < 3m+1 <= 4m < 2m sqrt(5).
```

Here `m>=1` and `sqrt(5)>2`. Hence `|b|<2m`, an exact integer bound.
Completing the norm square gives

```text
(2a+b)² = 5b²+4M.                               (3)
```

An exhaustive algorithm for `R_M` is therefore:

1. For each integer `b` from `1-2m` through `2m-1`, compute
   `D=5b²+4M`.
2. If `D` is a nonnegative perfect square, take both signed integer
   square roots `t` of `D`. Retain `a=(t-b)/2` only if `t-b` is even.
3. Retain `a+b phi` only if the exact real comparisons
   `m<=a+b phi<m(1+phi)` hold. Deduplicate `t=0`.

Every retained pair has norm `M` by (3), and every seed satisfies all
three filters by the preceding bound. Thus the algorithm terminates,
produces *exactly* `R_M`, and decides solvability without a class-number,
ideal-factorization, or unbounded search assumption. Its `O(m)` candidate
count is a bound on trial `b` values, not a complexity claim about the
bit cost of large-integer square roots.

## Exact boundary cases and illustrations

If `M=0`, then `N(z)=z z'=0` in a field forces `z=0`; `S_0={0}` is one
fixed orbit, and the positive interval construction is not used.
For `M!=0`, every nonempty orbit is infinite because `epsilon>1` and
its distinct powers act on a nonzero element.

The exact search finds `R_1={1}` and `R_{-1}={phi}`, consistent with
ROOT-92. It finds `R_2=∅`: independently, modulo 2 the polynomial
`a²+ab-b²` is zero only when `a,b` are both even, in which case the
norm is divisible by 4 and cannot be 2. By contrast,

```text
R_11={4+5phi, 5+7phi},
Q(4,5)=16+20-25=11,
Q(5,7)=25+35-49=11.                            (4)
```

The two values are distinct positive representatives within
`[11,11epsilon)`; exact enumeration verifies no other seeds in the
finite range. This is a concrete counterexample to a single-orbit
assumption. These examples illustrate the theorem; the universal
classification rests on the reduction and exhaustive bound above.

Finally, `N(phi)=-1` gives a bijection `S_M -> S_{-M}` and therefore
between their `U_1`-orbit sets; it is *not* a norm-preserving action
on `S_M` when `M!=0`. This theorem concerns the full `Z[phi]` ring,
not the visible order `Z[sqrt(5)]` or arbitrary quadratic fields.

## Release gate

This is private internal proof completion. Human mathematical review,
final citation/rights review, and portfolio visibility approval remain
required before external release. No biological or symbolic claim is made.
