# ROOT-40: Comparative Continued Fractions

Status: draft-started
Claim stage: comparative approximation draft, not publication-ready

## 1. Why Compare Roots

ROOT-38 studied `sqrt(2)` as a single continued-fraction case. ROOT-39 showed
how its convergents connect to a Pell norm equation.

ROOT-40 widens the view without leaving square roots. It compares:

- `sqrt(2)`;
- `sqrt(3)`;
- `sqrt(5)`.

The goal is not to make a table of decimals. The goal is to compare exact
recurring structures.

## 2. Three Patterns

The first three patterns are:

```text
sqrt(2) = [1; 2, 2, 2, ...]
sqrt(3) = [1; 1, 2, 1, 2, ...]
sqrt(5) = [2; 4, 4, 4, ...]
```

Equivalently:

```text
sqrt(2) = [1; overline(2)]
sqrt(3) = [1; overline(1, 2)]
sqrt(5) = [2; overline(4)]
```

## 3. Status Map

![Comparative continued fractions](figures/comparative-continued-fractions.svg)

| Root | Continued fraction | Period length | Initial convergents |
|---|---|---:|---|
| `sqrt(2)` | `[1; overline(2)]` | 1 | `1/1, 3/2, 7/5, 17/12` |
| `sqrt(3)` | `[1; overline(1, 2)]` | 2 | `1/1, 2/1, 5/3, 7/4` |
| `sqrt(5)` | `[2; overline(4)]` | 1 | `2/1, 9/4, 38/17, 161/72` |

## 4. What Changes

The integer part changes:

- `sqrt(2)` begins with `1`;
- `sqrt(3)` begins with `1`;
- `sqrt(5)` begins with `2`.

The period changes:

- `sqrt(2)` repeats one term;
- `sqrt(3)` repeats two terms;
- `sqrt(5)` repeats one term.

So ROOT should not flatten all square roots into one visual pattern. The shared
fact is periodicity; the local structure differs by root.

## 5. What Stays Stable

All three roots are quadratic irrationalities. Their continued fractions repeat
because the algebraic remainder process eventually returns to a previous form.

ROOT-40 records this as a source-gated theorem target:

```text
Quadratic irrationalities have eventually periodic continued fractions.
```

This draft uses examples. It does not prove the theorem.

## 6. Boundary

ROOT-40 does not say:

- all irrational numbers have periodic continued fractions;
- repeated continued fractions are symbolic evidence;
- approximation replaces exact root structure;
- `sqrt(2)`, `sqrt(3)`, and `sqrt(5)` exhaust the interesting cases.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 7. Publication Gate

Before publication, ROOT-40 needs:

- a standard continued-fraction reference;
- a proof or citation for the periodicity theorem;
- verified convergent tables for each root;
- a decision about whether this becomes an atlas page or proof essay.

## 8. Next Move

ROOT can continue by:

1. deriving `sqrt(3)` directly, as ROOT-38 did for `sqrt(2)`;
2. building a comparative Pell/norm table;
3. moving from real quadratic fields to complex roots.
