# ROOT-94: How full Q(sqrt(5)) norm orbits meet the visible order

Status: private, internally proof-complete; not approved for external release
Claim class: mathematical theorem and exact orbit crosswalk

## Two orders and two unit groups

Let `phi=(1+sqrt(5))/2`, `O=Z[phi]`, and `A=Z[sqrt(5)]`. By
`sqrt(5)=2phi-1`, the visible order is exactly

```text
A={a+b phi : a,b in Z and b even}.                   (1)
```

ROOT-92 proves `O^×={±phi^n:n in Z}`. To find which of those units
belong to `A`, reduce phi powers in the `(1,phi)` basis modulo 2:

| exponent modulo 3 | coordinate parity of `phi^n` |
|---:|---|
| `0` | `(1,0)` |
| `1` | `(0,1)` |
| `2` | `(1,1)` |

Indeed `phi²=1+phi` and `phi³=1+2phi≡1 (mod 2O)`. This table is
periodic for negative as well as positive exponents because phi is a
unit modulo `2O`. Sign does not affect parity. A full-ring unit lies
in `A` iff its phi coefficient is even; its inverse has exponent of
the same residue class condition. Hence

```text
A^×={±phi^(3n)}={±(2+sqrt(5))^n},
U_A={u in A^×:N(u)=1}={±phi^(6n)}={±nu^n},
nu=phi^6=(2+sqrt(5))²=9+4sqrt(5).                 (2)
```

Here `N(phi³)=-1`, so the even `3n` exponents give the norm-one
subgroup. The full-ring norm-one group is `U_O={±epsilon^n}` with
`epsilon=phi²`; therefore `U_A` has index three in `U_O`.
Membership in `A`, not merely norm `±1`, is essential in (2).

## Parity of a fixed norm

Write `Q(a,b)=N(a+b phi)=a²+ab-b²`. Modulo 2,

```text
Q(a,b) ≡ a²+ab+b² ≡ a+ab+b (mod 2).              (3)
```

The last expression is zero only at `(a,b)≡(0,0) (mod 2)`; it is
one at each of `(1,0)`, `(0,1)`, and `(1,1)`. Thus:

- If `M` is even, every solution of `Q(a,b)=M` has both coordinates
  even, so `4|M` and every full-ring solution already lies in `A`.
- If `M` is odd, every solution has a nonzero parity vector.
- If `M≡2 (mod 4)`, there is no solution in either order.

These are necessary parity conditions, not assertions that every odd
or multiple-of-four M is represented.

## A three-step residue cycle

Multiplication by `epsilon=1+phi` sends `(a,b)` to
`(a+b,a+2b)`. Modulo 2 the matrix is

```text
A_epsilon ≡ [1 1; 1 0] (mod 2),
(1,0) -> (1,1) -> (0,1) -> (1,0),
(0,0) -> (0,0).                                   (4)
```

Only `(1,0)` among the nonzero vectors has even phi coefficient.
Consequently, as a full `U_O` orbit is traversed by powers of
`epsilon`, an odd-norm orbit meets `A` at exactly one exponent class
modulo 3; an even-norm nonempty orbit (necessarily `4|M`) lies
entirely in `A`.

For `M!=0`, the visible-order `U_A` action is free on a solution:
`z u=z` implies `u=1` by cancellation in the field. In an odd-norm
full orbit, its visible members form one `U_A` orbit, because the
permitted exponents differ by multiples of three. In a nonzero
multiple-of-four full orbit, all members are visible; the three
exponent classes modulo three form three distinct `U_A` orbits.
The sign `-1` belongs to both groups and adds no extra class.

## Exact crosswalk from ROOT-93 seeds

Let `S_M^O={z in O:N(z)=M}`, `S_M^A=S_M^O∩A`, and let `R_M` be
ROOT-93's positive representative set in `[m,m epsilon)`, where
`m=|M|` and `M!=0`. For each `r` in `R_M`, the three values
`r`, `r epsilon`, `r epsilon²` lie in `[m,m nu)` because
`nu=epsilon³`. Define

```text
T_M={r epsilon^j : r in R_M, j=0,1,2,
                 phi coefficient of r epsilon^j is even}.       (5)
```

Every visible solution is `±r epsilon^k` for exactly one `r∈R_M`;
write `k=3q+j`, `j∈{0,1,2}`. It follows that (5) contains exactly
one representative for each visible `U_A` orbit, in the half-open
interval `[m,m nu)`. This gives the exact count, with `c_O(M)=|R_M|`:

| Norm condition | Full-ring solutions | Visible-order orbit count |
|---|---|---|
| `M=0` | `{0}` | one fixed orbit `{0}`; no positive interval |
| `M≡2 (mod 4)` | none | zero |
| `M` odd, nonzero | perhaps empty | `c_A(M)=c_O(M)` |
| `4|M`, `M!=0` | perhaps empty | `c_A(M)=3c_O(M)` |

For `M` divisible by four, equation (3) also yields
`S_M^O=2S_{M/4}^O`: all full solutions are even, and division by
two gives an integral full-ring element of norm `M/4`. This is a
separate full-ring scaling identity, not a visible-order unit action.

## Exact examples and boundary

ROOT-93 gives `R_1={1}`, so `T_1={1}`; the other two powers of
`epsilon` have odd phi coefficient. For `M=4`, `R_4={2epsilon}`,
since `2epsilon=2+2phi` lies in `[4,4epsilon)` and has norm 4.
Its three visible successors `2epsilon`, `2epsilon²`, `2epsilon³`
represent three visible-order orbits. The checker verifies these exact
coordinates and the three-orbit count. For `M=11`, the
two full-ring seeds yield exactly two visible-order orbits, one per
full orbit. `M=2` is empty in both orders.

The visible full-orbit correspondence is special to this index-two
order and this modulo-two three-cycle. It does not assert identical
unit groups, identical individual orbit sets, solvability for all M,
or the same split in other quadratic fields. Norm-minus-one units
swap M and -M; the count table concerns only norm-one actions.

## Release gate

This is private internal proof completion. Human mathematical review,
final citation/rights review, and portfolio visibility approval remain
required for external release. No symbolic or biological claim is made.
