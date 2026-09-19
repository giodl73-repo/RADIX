# ROOT-87: Quadratic Worlds and Norm-Preserving Ladders

Status: private, internally proof-complete; not approved for public release
Claim class: mathematical theorem and exact algebraic examples

## 1. What adjoining a root creates

Let `d` be a nonzero squarefree integer other than `1`, and choose one complex
square root `s` with `s^2=d`. Then

```text
K = Q(s) = {a + b s : a,b in Q}.
```

The coordinates are unique. If `(a-c)+(b-e)s=0` and `b!=e`, then `s` would
be rational. That is impossible: a negative `d` has no rational square root;
for positive squarefree `d>1`, a rational square equal to the integer `d`
would be an integer square, contradicting squarefreeness. Thus `b=e` and
`a=c`. Hence `{1,s}` is a basis and `K` has degree two over `Q`.

Addition is coordinatewise. Multiplication is closed:

```text
(a+b s)(c+e s) = (ac+dbe) + (ae+bc)s.           (1)
```

## 2. Conjugation and norm

Define `sigma(a+b s)=a-b s`. Equation (1), applied to the two conjugates,
shows `sigma(z+w)=sigma(z)+sigma(w)`,
`sigma(zw)=sigma(z)sigma(w)`, and `sigma(sigma(z))=z`.

The norm is the rational number

```text
N(a+b s) = (a+b s)(a-b s) = a^2-d b^2.         (2)
```

It is multiplicative, not by numerical pattern but by conjugation:

```text
N(zw) = zw sigma(zw)
      = zw sigma(z)sigma(w)
      = [z sigma(z)] [w sigma(w)]
      = N(z)N(w).                               (3)
```

For nonzero `z=a+b s`, `N(z)` cannot vanish. If `b=0`, then `a!=0` and
`N(z)=a^2!=0`. If `b!=0` and `N(z)=0`, equation (2) would give
`d=(a/b)^2`, impossible by the non-square argument above. Therefore

```text
z^(-1) = sigma(z)/N(z) in K.                   (4)
```

Equations (1)-(4) show directly that `K` is a field. Conjugation and norm do
not depend on choosing a geometric interpretation of `s`.

## 3. The visible integer order is a separate layer

Now let `D>1` be positive and squarefree. Work in

```text
R = Z[sqrt(D)] = {x+y sqrt(D) : x,y in Z}.
```

This is a subring of `K`, and its norm `x^2-Dy^2` is an integer. An element
`u` of `R` is a unit in `R` exactly when `N(u)=+1` or `-1`:

- If `N(u)=+/-1`, (4) gives `u^(-1)=+/-sigma(u)`, again in `R`.
- If `u` has an inverse `v` in `R`, then `1=N(uv)=N(u)N(v)` is a product of
  integers, so `N(u)=+/-1`.

Do not silently replace `R` with the full ring of integers `O_K`. For
`D=5`, `(1+sqrt(5))/2` is outside `Z[sqrt(5)]` but satisfies the monic
integer polynomial `T^2-T-1=0`; it is an algebraic integer. The unit examples
below are units in the *visible order*, with no fundamental-unit claim.

## 4. Why a norm-one unit preserves a Pell branch

Let `u=r+s sqrt(D)` be in `R` with `r^2-Ds^2=1`. For
`z=x+y sqrt(D)` of norm `M=x^2-Dy^2`, multiplication gives

```text
z u = x' + y' sqrt(D),
x' = r x + D s y,
y' = s x + r y.                                (5)
```

By (3), `x'^2-Dy'^2=N(zu)=N(z)N(u)=M`. In coordinates, (5) is the integer
matrix

```text
         [ r  D s ] [ x ]
[x',y'] = [        ] [   ] .
         [ s    r ] [ y ]
```

Its determinant is `r^2-Ds^2=1`, so its inverse is the integer matrix
`[[r,-Ds],[-s,r]]`. A norm-one unit therefore gives a bijection of the
integer solution set for each fixed norm value `M`. Repeated multiplication
produces a *ladder from a seed*, but this argument does not prove that a seed
exists for every `M` or that one ladder contains every solution.

The proof dependency is:

```text
unique two-coordinate form
  -> conjugation -> norm and inverse -> units in Z[sqrt(D)]
                                      -> determinant-one action -> fixed-M ladder
```

## 5. Three exact rows connected to ROOT-85

| `D` | Seed `z` | `N(z)=M` | Norm-one `u` | Product `zu` | Check |
|---:|---|---:|---|---|---|
| 2 | `1+sqrt(2)` | -1 | `3+2sqrt(2)` | `7+5sqrt(2)` | `7^2-2*5^2=-1` |
| 3 | `1+sqrt(3)` | -2 | `2+sqrt(3)` | `5+3sqrt(3)` | `5^2-3*3^2=-2` |
| 5 | `2+sqrt(5)` | -1 | `9+4sqrt(5)` | `38+17sqrt(5)` | `38^2-5*17^2=-1` |

The coefficient ratios `7/5`, `5/3`, and `38/17` also appear among ROOT-85's
continued-fraction convergents. Here they are consequences of exact
multiplication; that coincidence is an interface, not a proof that all norm
solutions are convergents.

## 6. The imaginary companion

With `d=-1`, write `s=i`. The same formulas give

```text
Q(i) = {a+bi : a,b in Q},
N(a+bi)=a^2+b^2.
```

For example, `(1+2i)(2+i)=5i`; the norms are `5`, `5`, and `25`.
This connects ROOT-37 to the Gaussian-integer norm used in the prime-root
proof chain. It does **not** transfer the real Pell ladder or its order claims
to the imaginary case.

## 7. Boundary and release gate

This packet proves elementary field, norm, and visible-order unit identities.
It does not classify fundamental units, all solutions of generalized Pell
equations, maximal orders, or all quadratic fields by arithmetic behavior.
It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
embryology, or developmental claim. Public release still requires independent
proof review, final citations, rights/licensing review, and portfolio
visibility approval.
