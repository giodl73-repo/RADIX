# Quadratic Worlds: Three-Layer Reader Map

Status: private coherence sheet for ROOT-87/88/89; not a fourth theorem or
public release. Use it to choose the correct coordinates before applying a
norm or unit matrix.

| Layer | Domain and coordinates | Norm | What the packet proves |
|---|---|---|---|
| Field, ROOT-87 §§1–2 | `K=Q(sqrt(d))`, `a+b sqrt(d)` with rational `a,b`; nonzero squarefree `d!=1` | `a²-db²` | Conjugation, multiplicative norm, and inverse of every nonzero field element. |
| Visible order, ROOT-87 §§3–4 | `R=Z[sqrt(D)]`, integer `a,b`; positive squarefree `D>1` in that packet | `a²-Db²` | Units have norm `±1`; norm-one units give integer fixed-`M` bijections in these coordinates. |
| Full ring, ROOT-88/89 | `O_K=Z[sqrt(d)]` for `d=2,3 mod4`; otherwise `O_K=Z[omega]`, `omega=(1+sqrt(d))/2`, integer `x,y` | For `d=1 mod4`: `Q_d(x,y)=x²+xy+k y²`, `k=(1-d)/4` | ROOT-88 classifies all algebraic integers. ROOT-89 gives full-basis unit actions for `d=1 mod4`, including negative `d`. |

The change of basis for `d=1 mod4` is exact:

```text
a+b sqrt(d) = (a-b)+2b omega,
[x,y]^T = B[a,b]^T,       B=[1 -1; 0 2].
```

Thus the visible order is the even-`y` sublattice of `O_K`, of additive
index two. `B` is not unimodular over `Z`; the two integer lattices are not
the same. For `d=2,3 mod4` there is no half-integral basis change and the
visible order is already full.

## Which matrix acts where?

| Unit and basis | Matrix | Determinant | Norm-set effect |
|---|---|---:|---|
| `u=a+b sqrt(D)` in visible `Z[sqrt(D)]` | `[[a,Db],[b,a]]` | `N(u)` | `+1`: bijects fixed `M`; ROOT-87 proves this case. |
| `u=r+s omega` in full `Z[omega]`, `d=1 mod4` | `[[r,-ks],[s,r+s]]` | `N(u)` | `+1`: bijects fixed `M`; `-1`: bijects `M` with `-M`. |

For a visible unit within the second row, the matrices agree under
`A_full=B A_visible B^-1` and preserve the even-`y` sublattice. A full-ring
unit outside the visible order has no visible-order matrix. These matrices
are coordinate statements, not claims of a seed for every `M` or a single
unit orbit covering a norm set.

## Exact cross-check rows

| Field | Element/action | Visible pair | Full pair or matrix | Meaning |
|---|---|---|---|---|
| `d=5` | `9+4sqrt(5)=5+8omega` | unit `(9,4)`; matrix `[[9,20],[4,9]]` | unit `(5,8)`; matrix `[[5,8],[8,13]]` | Same norm-one action on the visible sublattice. |
| `d=5` | `omega=(1+sqrt(5))/2` | outside visible order | unit `(0,1)`; matrix `[[0,1],[1,1]]` | Norm `-1`; swaps `M` and `-M`. |
| `d=5` | `2+sqrt(5)=1+2omega` | seed `(2,1)` | seed `(1,2)` | Norm `-1` in both bases. |
| `d=-3` | `omega=(1+sqrt(-3))/2` | outside visible order | matrix `[[0,-1],[1,1]]` | Norm `1`, order six: a finite cycle, not a Pell ladder. |

The proof dependency is `ROOT-87 field norm -> ROOT-88 full integer basis ->
ROOT-89 full-basis unit matrix`. The source support and remaining gates are
mapped in [source-custody.md](source-custody.md).

This sheet intentionally does not assert fundamental units, all-orbit
classification, general norm-equation solvability, or unique factorization.
