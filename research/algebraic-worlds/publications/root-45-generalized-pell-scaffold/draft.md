# ROOT-45: Generalized Pell Scaffold

Status: draft-started
Claim stage: equation-family scaffold, not publication-ready

## 1. Why a Scaffold Is Needed

ROOT-39 focused on `sqrt(2)` and the equations:

```text
x^2 - 2y^2 = 1
x^2 - 2y^2 = -1
```

ROOT-44 compared `D = 2`, `D = 3`, and `D = 5` and found different norm
patterns. The lesson is clear: the same norm formula organizes the cases, but
the right-hand side matters.

ROOT-45 gives this branch its vocabulary.

## 2. Shared Norm Form

In `Q(sqrt(D))`, conjugation sends:

```text
x + y sqrt(D) -> x - y sqrt(D)
```

The norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

So Pell-style equations are norm equations:

```text
x^2 - D y^2 = N
```

## 3. Status Map

![Generalized Pell scaffold](figures/generalized-pell-scaffold.svg)

| Branch | Equation | ROOT status |
|---|---|---|
| classical Pell | `x^2 - D y^2 = 1` | active scaffold |
| negative Pell | `x^2 - D y^2 = -1` | source-gated |
| generalized Pell | `x^2 - D y^2 = N` | source-gated |

## 4. Why the Branches Must Stay Separate

The `D = 2` rows from ROOT-39 make `+/-1` look especially natural:

```text
1/1, 3/2, 7/5, 17/12
```

produce norm values:

```text
-1, 1, -1, 1
```

But ROOT-44 showed that `D = 3` behaves differently in the early rows:

```text
-2, 1, -2, 1
```

That means ROOT should not describe every continued-fraction convergent as a
solution to `x^2 - D y^2 = +/-1`.

## 5. Unit Action

Norms multiply:

```text
N(ab) = N(a)N(b)
```

If one element has norm `N` and another has norm `1`, multiplying them gives a
new element with norm `N`.

This is the basic reason units matter in Pell-style equations. ROOT-45 records
the mechanism but does not classify all solutions.

## 6. What ROOT Will Not Say

ROOT-45 does not say:

- every equation `x^2 - D y^2 = N` has a solution;
- negative Pell is always solvable;
- signs `1` and `-1` carry symbolic force;
- the table from ROOT-44 proves general Pell theory.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 7. Publication Gate

Before publication, ROOT-45 needs:

- a standard Pell-equation reference;
- source coverage for negative Pell and generalized Pell;
- proof expansion for unit action and solution generation;
- examples where `N = -1` is not solvable, to prevent overgeneralization.

## 8. Next Move

ROOT can now continue by:

1. building a real-quadratic unit scaffold;
2. adding examples where negative Pell fails;
3. writing the reverse continued-fraction theorem direction; or
4. moving into complex roots from `Q(i)`.
