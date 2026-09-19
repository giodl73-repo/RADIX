# ROOT-88: The Full Quadratic Integer Ring

Status: private, internally proof-complete; not approved for external release
Claim class: mathematical theorem

## 1. Which integers belong to a root world?

ROOT-87 worked with `R=Z[sqrt(D)]` for its Pell-style action. That is always
an integer-coordinate subring, but need not contain every *algebraic integer*
in the field. An algebraic integer is a root of some monic polynomial with
integer coefficients. This packet determines the full set in every quadratic
field, including imaginary examples.

Let `d` be a nonzero squarefree integer other than `1`, put `s=sqrt(d)` and
`K=Q(s)`. The coordinates `a+bs`, `a,b in Q`, are unique by ROOT-87. Write
`O_K` for the algebraic integers in `K`. The result is

```text
O_K = Z[s]                  when d = 2 or 3 (mod 4),
O_K = Z[(1+s)/2]            when d = 1 (mod 4).       (1)
```

Squarefreeness excludes `d=0 mod 4`, even for negative `d`.

## 2. The integrality test we need

For `z=a+bs`, conjugation gives

```text
T(z)=z+sigma(z)=2a,
N(z)=z sigma(z)=a²-db²,
P_z(t)=t²-T(z)t+N(z), and P_z(z)=0.                 (2)
```

If `b!=0`, `z` is irrational and `P_z` is its monic irreducible polynomial
over `Q`: a reducible quadratic would have a rational root, while `z` has
nonzero irrational `s`-coordinate. The standard monic-factor form of Gauss's
lemma says that a monic rational irreducible factor of a monic polynomial in
`Z[t]` also lies in `Z[t]`. Therefore

```text
b!=0: z is an algebraic integer
       iff T(z) and N(z) are integers.                 (3)
```

The reverse direction needs no Gauss lemma: if `T,N` are integers, (2) is
already a monic integer polynomial annihilating `z`. For `b=0`, the rational
root theorem says a rational algebraic integer is an ordinary integer; this
also agrees with (3), since `T=2a` and `N=a²` integral force `a` integral.
Indeed, writing `a=m/n` in lowest terms, `a²` integral implies `n²|m²`, so
`n=1`. Thus the trace-and-norm test is valid for every `z in K`.

The one imported elementary fact is the monic-factor lemma, not the quadratic
classification itself. Chen Proposition 3.9 records it and its Gauss-lemma
proof; ROOT does not claim to have independently proved general Gauss lemma.

## 3. Denominators collapse to halves

Suppose `z=a+bs` is integral. Set `x=2a in Z` by (3), and `y=2b in Q`.
Equation (2) gives

```text
d y² = x² - 4N(z) in Z.                           (4)
```

Write `y=m/n` in lowest terms with `n>0`. Since `d m²/n²` is an integer,
`n²` divides `d m²`, and coprimality of `m,n` yields `n²|d`. A squarefree
integer has no nontrivial square divisor, hence `n=1`: `y in Z`. Therefore
every algebraic integer has the form

```text
z=(x+y s)/2,  x,y in Z,  x²-dy² = 0 (mod 4).     (5)
```

Conversely, any pair of integers satisfying (5) gives `T(z)=x in Z` and
`N(z)=(x²-dy²)/4 in Z`, so (2) proves `z` integral. Thus (5) is an *if and
only if* coordinate test, not just a necessary filter.

## 4. The mod-four fork

An integer square is `0` or `1` modulo four. If `y` is even, (5) forces `x`
even, so `z in Z[s]`. If `y` is odd, then (5) requires `x²=d mod 4`. This is
possible only when `d=1 mod 4`, and then `x` is odd. We obtain the exact
parity alternatives:

| `d mod 4` | Allowed `(x,y)` parity | Resulting coordinates |
|---|---|---|
| `2` or `3` | even, even only | `a,b in Z` |
| `1` | even, even or odd, odd | both integral or both half-integral |

For `d=1 mod 4`, define `omega=(1+s)/2`. Every allowed pair from (5) can be
written

```text
(x+y s)/2 = (x-y)/2 + y omega,                    (6)
```

where `(x-y)/2` and `y` are integers. Conversely, `omega` satisfies

```text
omega²-omega+(1-d)/4=0,                          (7)
```

a monic integer polynomial. More explicitly, each `m+n omega` has trace
`2m+n` and norm `m²+mn+n²(1-d)/4`, both integers; (2) then proves it is
integral. Likewise every `m+ns` has integral trace `2m` and norm `m²-dn²`.
Both inclusions in (1) now follow. This is a classification for every
nonzero squarefree `d!=1`, not merely the five examples below.

The proof flow is:

```text
monic minimal polynomial -> integral trace and norm
  -> squarefree denominator bound -> half-integer coordinates
  -> parity modulo four -> one of two integer bases
```

## 5. Five diagnostic root worlds

| `d` | `d mod 4` | Full integer ring | Contrast |
|---:|---:|---|---|
| -1 | 3 | `Z[i]` | Gaussian integers; no half-step |
| -3 | 1 | `Z[(1+sqrt(-3))/2]` | Half-step is integral; its norm is 1 |
| 2 | 2 | `Z[sqrt(2)]` | ROOT-87's visible order is full |
| 3 | 3 | `Z[sqrt(3)]` | ROOT-87's visible order is full |
| 5 | 1 | `Z[(1+sqrt(5))/2]` | `phi=(1+sqrt(5))/2` has norm -1 |

When `d=1 mod 4`, `Z[s]` is the subset of `Z[omega]` with an even `omega`
coefficient: `s=2omega-1`. Its additive index is exactly two. This is a
statement about the two integer lattices, not about unique factorization or
the number of unit orbits. The ROOT-87 norm-one matrices still act correctly
on their *visible-order* integer pairs; this theorem does not silently
extend those coordinate matrices to all of `O_K`.

## 6. Boundary and release gate

This packet classifies algebraic integers in quadratic fields. It does not
prove that these rings are unique-factorization domains, identify fundamental
units, classify every Pell orbit, or treat nonsquarefree radicands without
first reducing them to a squarefree field parameter. It makes no symbolic,
biological, medical, or developmental claim. External release still needs
independent proof review, final citation/rights check, and portfolio approval.
