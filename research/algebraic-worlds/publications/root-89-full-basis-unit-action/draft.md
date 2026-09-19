# ROOT-89: Unit Actions in the Full Quadratic Integer Basis

Status: private, internally proof-complete; not approved for external release
Claim class: mathematical theorem and exact examples

## 1. The missing coordinates

ROOT-87 proved that norm-one units act by integer matrices in the *visible*
order `Z[sqrt(D)]`. ROOT-88 showed that for squarefree `d=1 mod 4` the full
integer ring is larger. This packet gives the corresponding action on every
algebraic integer, not just those with integer `sqrt(d)` coordinates.

Let `d` be a nonzero squarefree integer with `d=1 mod 4` and `d!=1`. Put

```text
omega = (1+sqrt(d))/2,
k = (1-d)/4 in Z,
O_K = Z[omega] = {x+y omega : x,y in Z}.           (1)
```

The last equality is ROOT-88's classification, not a new assumption about
all radicands. Since `omega²-omega+k=0`, we have

```text
omega² = omega-k,          sigma(omega)=1-omega.  (2)
```

The conjugate of `x+y omega` is `(x+y)-y omega`, so its integer norm is

```text
Q_d(x,y)=N(x+y omega)=x²+xy+k y².                (3)
```

## 2. Multiplication is an integer matrix

Take `u=r+s omega` and `z=x+y omega` in `O_K`. Using (2),

```text
zu = (rx-k s y) + (s x+(r+s)y) omega.

       [ r  -k s ] [ x ]
A_u =  [         ],  A_u [   ] = [x',y']^T.     (4)
       [ s   r+s ] [ y ]
```

Every entry is integral. Its determinant is

```text
det(A_u)=r(r+s)+k s²=r²+rs+k s²=N(u).            (5)
```

This is also the norm-multiplicativity identity in coordinates:

```text
Q_d(A_u(x,y))=N(zu)=N(u) Q_d(x,y).               (6)
```

Conjugation keeps `O_K` closed, because
`sigma(u)=(r+s)-s omega`. Hence `u` is a unit of the full ring exactly when
`N(u)=±1`: if the norm is `±1`, `u^-1=±sigma(u)` is integral; conversely the
norms of `u` and its integral inverse multiply to `1`, so each is `±1`.
For either sign, the integer inverse matrix is

```text
A_u^(-1) = N(u) [ r+s   k s ] .                 (7)
                  [ -s     r  ]
```

The factor `N(u)` is its own reciprocal when `N(u)=±1`. Thus:

- If `N(u)=1`, `A_u` is in `SL(2,Z)` and bijects the integer solutions of
  `Q_d(x,y)=M` with themselves, for every integer `M`.
- If `N(u)=-1`, `A_u` has determinant `-1` and bijects the solutions at `M`
  with those at `-M`.

These are statements about *sets*, including empty sets. No seed-existence,
single-orbit, or fundamental-unit result is hidden in “bijection.”

The dependency flow is:

```text
ROOT-88 full integer basis -> omega² relation -> multiplication matrix
       ROOT-87 norm law  -----------------------> determinant and Q scaling
                                                 -> ±M branch bijections
```

## 3. The `d=5` half-integer action

Here `k=-1`, `omega=(1+sqrt(5))/2=phi`, and
`Q_5(x,y)=x²+xy-y²`. The full-ring element `omega` has norm `-1`, though it
does not belong to `Z[sqrt(5)]`. Its action is

```text
A_omega = [ 0  1 ] ,   det(A_omega)=-1.
          [ 1  1 ]
```

It swaps `M` and `-M`. Squaring gives the norm-one unit
`omega²=1+omega` and

```text
A_(1+omega) = [ 1  1 ] ,   det=1.
              [ 1  2 ]
```

For example, `z=2+omega` has norm `5` and
`(2+omega)(1+omega)=3+4omega`, also of norm `5`:

```text
Q_5(2,1)=4+2-1=5,
Q_5(3,4)=9+12-16=5.                            (8)
```

The exact row is not a proof that every norm-five solution lies in this
orbit; equation (6) is the proof of preservation.

## 4. How ROOT-87 sits inside this action

When `d=1 mod 4`, the visible order has even `omega` coefficient:

```text
a+b sqrt(d)=(a-b)+2b omega,
[x,y]^T = B[a,b]^T,    B = [1 -1; 0 2].          (9)
```

For a visible-order unit `u=a+b sqrt(d)=(a-b)+2b omega`, the full-basis
matrix is

```text
A_full = [ a-b  (d-1)b/2 ] = B A_visible B^(-1),
         [ 2b       a+b   ]

A_visible = [a  d b; b  a].                      (10)
```

Although `B^(-1)` has halves, the result is integral. Multiplication by a
visible unit preserves the even-`y` sublattice and its inverse does too;
on that sublattice (10) is exactly ROOT-87's action in changed coordinates.
For ROOT-87's `d=5` unit `9+4sqrt(5)=5+8omega`, (10) reads

```text
A_visible=[9 20; 4 9],  A_full=[5 8; 8 13].    (11)
```

The full-basis action additionally admits units such as `omega`, which have
no visible-order coordinate pair. The old theorem remains correct but is
strictly narrower.

## 5. The imaginary contrast

For `d=-3`, `k=1`, `omega=(1+sqrt(-3))/2` has norm `1` and

```text
A_omega=[0 -1; 1 1],    A_omega^3=-I,
A_omega^6=I.                                    (12)
```

The same determinant-one theorem holds, but multiplication by this unit
cycles rather than making an unbounded Pell ladder. Indeed
`Q_-3(x,y)=x²+xy+y²` is positive for every nonzero integer pair, so no
norm-`-1` unit exists in this example. “Ladder” is useful for particular
real quadratic units, not a universal consequence of determinant one.

## 6. Boundary and release gate

For `d=2,3 mod4`, the full basis is already `1,sqrt(d)` and ROOT-87's
matrix applies directly. This packet does not classify unit groups,
fundamental units, orbit counts, or solvability of any norm equation. It
makes no symbolic, biological, medical, or developmental claim. External
release needs independent proof review, final citation/rights check, and
portfolio visibility approval.
