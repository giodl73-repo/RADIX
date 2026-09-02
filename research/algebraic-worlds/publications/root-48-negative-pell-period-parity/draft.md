# ROOT-48: Negative Pell Period Parity

Status: draft-started
Claim stage: theorem scaffold, not publication-ready

## 1. Why Parity Comes Next

ROOT-47 showed that some negative Pell branches are live and some are blocked.
It used local modular obstructions for `D = 3` and `D = 7`.

That was enough to prevent overgeneralization, but it was not the global rule.

ROOT-48 records the classical switch:

```text
period length of sqrt(D)
```

decides whether the negative Pell equation has a solution.

## 2. The Theorem Scaffold

Let `D` be a nonsquare positive integer. Write the continued fraction of
`sqrt(D)` as:

```text
sqrt(D) = [a0; overline(a1, a2, ..., aL)]
```

where `L` is the period length.

The negative Pell branch:

```text
x^2 - D y^2 = -1
```

is solvable exactly when:

```text
L is odd
```

If `L` is even, there is no integer solution to the negative Pell equation.

## 3. Status Map

![Negative Pell period parity](figures/negative-pell-period-parity.svg)

The map is:

```text
sqrt(D) periodic CF -> period length L
L odd -> negative Pell seed
L even -> no -1 branch
```

## 4. Sample Rows

| D | Continued-fraction period length | Negative Pell status | Witness |
|---:|---:|---|---|
| `2` | `1` | live | `1^2 - 2(1^2) = -1` |
| `3` | `2` | blocked | no integer solution |
| `5` | `1` | live | `2^2 - 5(1^2) = -1` |
| `7` | `4` | blocked | no integer solution |
| `13` | `5` | live | `18^2 - 13(5^2) = -1` |

This table connects the examples from ROOT-47 to a continued-fraction
criterion.

## 5. Why Convergents Are Involved

Continued-fraction convergents produce fractions:

```text
p_n / q_n
```

that approximate `sqrt(D)` especially well.

The Pell bridge is the integer expression:

```text
p_n^2 - D q_n^2
```

For square-root continued fractions, the convergents at period endpoints carry
the sign and size information needed for Pell equations. In the odd-period
case, the endpoint produces a norm `-1` seed.

ROOT-48 does not yet give the full determinant and complete-quotient proof. It
marks exactly where that proof must be added.

## 6. What This Adds to ROOT

The previous pieces now fit together:

1. ROOT-43: nonsquare integer square roots have periodic continued fractions;
2. ROOT-45: Pell equations are norm-equation branches;
3. ROOT-46: norm-`1` units generate ladders on nonempty branches;
4. ROOT-47: some negative branches are empty;
5. ROOT-48: period parity predicts the negative branch's existence.

This is the first global decision rule in the Pell sequence.

## 7. Boundary

ROOT-48 does not say:

- the period-parity theorem is proved here;
- every Pell-family equation is decided by this parity;
- local obstruction checks are obsolete;
- squarefree-reduction details have been handled;
- odd and even periods carry symbolic force;
- parity has biological or developmental meaning.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-48 needs:

- a standard source for the period-parity theorem;
- a proof appendix for convergent norm identities;
- notation alignment with ROOT-38 through ROOT-43;
- a larger verified table of `D`, period length, and negative Pell status.

## 9. Next Move

ROOT can now continue by:

1. building a broader verified `D` table;
2. writing the convergent norm identity proof appendix;
3. returning to constructibility with angle trisection; or
4. opening complex quadratic roots from `Q(i)`.
