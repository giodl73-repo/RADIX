# ROOT-51: Convergent Norm Identity

Status: draft-started
Claim stage: proof-appendix scaffold, not publication-ready

## 1. Why This Appendix Comes Next

ROOT-48 stated the period-parity scaffold for negative Pell. ROOT-49 checked a
small `D` table. ROOT-50 made that table reproducible.

The remaining gap is the bridge from continued fractions to Pell norms.

ROOT-51 starts that bridge with the convergent recurrence and norm identity:

```text
p_n^2 - D q_n^2
```

## 2. Convergent Recurrence

For a continued fraction:

```text
[a_0; a_1, a_2, ...]
```

define convergents:

```text
p_n / q_n
```

by:

```text
p_n = a_n p_{n-1} + p_{n-2}
q_n = a_n q_{n-1} + q_{n-2}
```

with:

```text
p_{-2} = 0, p_{-1} = 1
q_{-2} = 1, q_{-1} = 0
```

These formulas generate integer numerator-denominator pairs.

## 3. Determinant Identity

The standard determinant identity is:

```text
p_n q_{n-1} - p_{n-1} q_n = (-1)^{n-1}
```

The induction step is direct:

```text
p_n q_{n-1} - p_{n-1} q_n
= (a_n p_{n-1} + p_{n-2})q_{n-1}
  - p_{n-1}(a_n q_{n-1} + q_{n-2})
= p_{n-2}q_{n-1} - p_{n-1}q_{n-2}
= -(p_{n-1}q_{n-2} - p_{n-2}q_{n-1})
```

So the determinant flips sign at each step. The base case gives the claimed
alternating sign.

This identity proves consecutive convergents are adjacent in a strong integer
sense:

```text
|p_n q_{n-1} - p_{n-1} q_n| = 1
```

## 4. From Convergent to Norm

For `sqrt(D)`, take the convergent pair `(p_n, q_n)` and form:

```text
p_n + q_n sqrt(D)
```

In the quadratic field, conjugation sends:

```text
p_n + q_n sqrt(D) -> p_n - q_n sqrt(D)
```

Therefore the norm is:

```text
N(p_n + q_n sqrt(D))
= (p_n + q_n sqrt(D))(p_n - q_n sqrt(D))
= p_n^2 - D q_n^2
```

This is the Pell candidate expression.

## 5. Example Rows

For `sqrt(2)`, the convergents include:

```text
1/1, 3/2, 7/5
```

and:

```text
1^2 - 2(1^2) = -1
3^2 - 2(2^2) = 1
7^2 - 2(5^2) = -1
```

For `sqrt(5)`, the first useful convergent is:

```text
2/1
```

and:

```text
2^2 - 5(1^2) = -1
```

For `sqrt(13)`, ROOT-49 records:

```text
18/5
```

and:

```text
18^2 - 13(5^2) = -1
```

## 6. What Remains Gated

ROOT-51 does not yet prove why the period endpoint has the required sign in
the odd-period case, or why even period blocks the negative branch.

Those statements belong to the period-parity theorem from ROOT-48. ROOT-51
only supplies the local algebraic bridge:

```text
convergent pair -> quadratic-field element -> Pell norm
```

## 7. Boundary

ROOT-51 does not say:

- the full negative Pell theorem is proved here;
- every convergent gives norm `1` or `-1`;
- determinant signs carry symbolic meaning;
- parity or norm signs encode natural-form claims.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-51 needs:

- a standard continued-fraction source;
- a full base-case and indexing review;
- integration with the complete-quotient notation from ROOT-43;
- expansion into the period-endpoint proof if ROOT promotes ROOT-48.

## 9. Next Move

ROOT can now continue by:

1. proving the period-endpoint sign formula;
2. expanding the generated table range;
3. building a real-quadratic unit table; or
4. opening complex quadratic roots from `Q(i)`.
