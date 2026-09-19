# ROOT-86: What "Best Approximation" Means

Status: private, internally proof-complete; not approved for public release
Claim class: mathematical theorem

## 1. Two different distances

For a rational `p/q` with `q > 0`, ordinary distance from an irrational real
`alpha` is `|alpha-p/q|`. The *second-kind* error is `|q alpha-p|`, which equals
`q |alpha-p/q|`. Changing `q` changes the weighting. ROOT-86 proves an
optimality result for the second-kind error, not for ordinary distance.

## 2. Exact theorem

Write the regular simple continued fraction of `alpha` as
`[a_0; a_1, a_2, ...]`, and let `p_n/q_n` be its convergents, where `q_n > 0`.
For every `n >= 1` and every pair of integers `(p,q)` satisfying

```text
0 < q < q_(n+1),
(p,q) != (p_n,q_n),
```

we have the strict inequality

```text
|q alpha - p| > |q_n alpha - p_n|.                 (1)
```

Thus the `n`th convergent is the unique integer pair with least second-kind
error before the next convergent's denominator becomes available. The use of
`n >= 1` avoids the possible initial equality `q_0=q_1=1`.

## 3. Adjacent convergents form an integer basis

Use the standard recurrence

```text
p_(-2)=0, p_(-1)=1;  p_k=a_k p_(k-1)+p_(k-2),
q_(-2)=1, q_(-1)=0;  q_k=a_k q_(k-1)+q_(k-2).
```

The adjacent determinant is

```text
Delta_n = p_n q_(n+1) - p_(n+1) q_n = (-1)^(n+1).
```

At `n=0`, direct substitution gives `Delta_0=-1`. The recurrence gives
`Delta_n=-Delta_(n-1)`, proving the formula by induction. Consequently the
vectors `(p_n,q_n)` and `(p_(n+1),q_(n+1))` form a basis of `Z^2`: every
integer pair `(p,q)` has unique integer coefficients `A,B` such that

```text
(p,q) = A (p_n,q_n) + B (p_(n+1),q_(n+1)).       (2)
```

## 4. Consecutive signed errors alternate and shrink

Put `e_k = q_k alpha-p_k` and let `t=alpha_(n+2)` be the complete quotient
after `a_(n+1)`. Because the continued fraction is infinite and regular,
`t>1`. The exact tail identity is

```text
alpha = (p_(n+1)t + p_n) / (q_(n+1)t + q_n).
```

With positive denominator `H=q_(n+1)t+q_n`, substitution gives

```text
e_n     = t (q_n p_(n+1)-p_n q_(n+1)) / H,
e_(n+1) =   (q_(n+1)p_n-p_(n+1)q_n) / H.
```

The determinant has absolute value one, so these errors have opposite signs
and `|e_n|=t|e_(n+1)|>|e_(n+1)|`.

## 5. The denominator strip forces the result

For a candidate with `0<q<q_(n+1)`, write (2). Then
`q=A q_n+B q_(n+1)` and `q alpha-p=A e_n+B e_(n+1)`. The complete case split
is the visual proof:

| `B` | Consequence of the denominator strip | Error comparison |
|---|---|---|
| `B>0` | `A<0` | `A e_n` and `B e_(n+1)` have the same sign; magnitude is at least `|e_n|+|e_(n+1)|`. |
| `B<0` | `A>0` | The two error terms again have the same sign; magnitude is at least `|e_n|+|e_(n+1)|`. |
| `B=0` | `A>=1` | Error is `A|e_n|`; equality occurs only at `A=1`, the excluded pair `(p_n,q_n)`. |

There is no unexamined sign case. Every other pair has error strictly larger
than `|e_n|`, which proves (1). Notice that the argument uses `p,q` as integer
pairs, so it also covers unreduced fractions without a special exception.

## 6. Three ROOT-85 examples

| `alpha` | Convergent | `q_(n+1)` | Exact second-kind error | Meaning |
|---|---|---:|---|---|
| `sqrt(2)` | `3/2` (`n=1`) | 5 | `|2sqrt(2)-3|` | No other integer pair with `0<q<5` improves it. |
| `sqrt(3)` | `2/1` (`n=1`) | 3 | `|sqrt(3)-2|` | No other integer pair with `0<q<3` improves it. |
| `sqrt(5)` | `9/4` (`n=1`) | 17 | `|4sqrt(5)-9|` | No other integer pair with `0<q<17` improves it. |

These examples illustrate the theorem; the determinant/tail proof, not an
enumeration, establishes it for all irrational real `alpha`.

## 7. Why the metric boundary matters

For `sqrt(6)=[2; overline(2,4)]`, `5/2` is a convergent and the next one is
`22/9`. Yet `12/5` has denominator `5<9` and is closer in *ordinary*
distance: `sqrt(6)` lies between `12/5` and `5/2`, and
`sqrt(6)<49/20`, their midpoint, because `6<2401/400`. Therefore
`|sqrt(6)-12/5|<|sqrt(6)-5/2|`. This does not contradict (1): the scaled
error `|5sqrt(6)-12|` is larger than `|2sqrt(6)-5|`.

## 8. Scope and release gate

ROOT-86 does not prove that only convergents can be best approximations of the
first kind, nor the full Lagrange periodicity equivalence. It makes no
biological, medical, mystical, or symbolic claim. Final public circulation
still requires proof-polish review, complete citation formatting,
rights/licensing review, and portfolio visibility approval.
