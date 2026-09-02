# ROOT-41: Continued Fraction Derivations

Status: draft-started
Claim stage: derivation draft, not publication-ready

## 1. Why Derive the Patterns

ROOT-40 compared the continued fractions:

```text
sqrt(2) = [1; overline(2)]
sqrt(3) = [1; overline(1, 2)]
sqrt(5) = [2; overline(4)]
```

ROOT-41 derives the two patterns that ROOT-40 listed without proof:
`sqrt(3)` and `sqrt(5)`.

The point is simple: repeated continued fractions come from exact remainder
cycles. They do not come from decimal pattern spotting.

## 2. Deriving sqrt(3)

Start with:

```text
sqrt(3) = 1 + (sqrt(3) - 1)
```

Invert the remainder:

```text
1 / (sqrt(3) - 1)
```

Rationalize:

```text
1 / (sqrt(3) - 1) = (sqrt(3) + 1) / 2
```

This has integer part `1`, so:

```text
(sqrt(3) + 1) / 2 = 1 + (sqrt(3) - 1) / 2
```

Invert the new remainder:

```text
2 / (sqrt(3) - 1) = sqrt(3) + 1
```

This has integer part `2`, so:

```text
sqrt(3) + 1 = 2 + (sqrt(3) - 1)
```

The original remainder `sqrt(3) - 1` has returned. Therefore:

```text
sqrt(3) = [1; overline(1, 2)]
```

## 3. Deriving sqrt(5)

Start with:

```text
sqrt(5) = 2 + (sqrt(5) - 2)
```

Invert the remainder:

```text
1 / (sqrt(5) - 2)
```

Rationalize:

```text
1 / (sqrt(5) - 2) = sqrt(5) + 2
```

This has integer part `4`, so:

```text
sqrt(5) + 2 = 4 + (sqrt(5) - 2)
```

The original remainder `sqrt(5) - 2` has returned. Therefore:

```text
sqrt(5) = [2; overline(4)]
```

## 4. Status Map

![Continued fraction derivations](figures/continued-fraction-derivations.svg)

| Root | Remainder cycle | Continued fraction | First convergents |
|---|---|---|---|
| `sqrt(3)` | two-step cycle | `[1; overline(1, 2)]` | `1/1, 2/1, 5/3, 7/4, 19/11, 26/15` |
| `sqrt(5)` | one-step cycle | `[2; overline(4)]` | `2/1, 9/4, 38/17, 161/72` |

## 5. What This Teaches ROOT

ROOT now has three layers for continued fractions:

- ROOT-38 derives `sqrt(2)`;
- ROOT-40 compares `sqrt(2)`, `sqrt(3)`, and `sqrt(5)`;
- ROOT-41 derives the two non-`sqrt(2)` comparison cases.

The common feature is exact return of a remainder. The differences are also
important:

- `sqrt(3)` returns after two repeating terms;
- `sqrt(5)` returns after one repeating term;
- the first integer part depends on the root.

## 6. Boundary

ROOT-41 does not say:

- all irrational continued fractions repeat;
- cycle length carries symbolic meaning;
- `sqrt(3)` and `sqrt(5)` behave identically;
- examples replace the general periodicity theorem.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 7. Publication Gate

Before publication, ROOT-41 needs:

- a standard continued-fraction reference;
- a proof or citation for the square-root continued-fraction algorithm;
- independent verification of convergent rows;
- a decision about whether the general periodicity theorem gets its own packet.

## 8. Next Move

ROOT can now continue by:

1. building the general periodicity theorem scaffold; or
2. building a Pell/norm comparison table for `D = 2`, `D = 3`, and `D = 5`.
