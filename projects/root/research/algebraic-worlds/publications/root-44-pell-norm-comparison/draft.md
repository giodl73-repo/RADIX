# ROOT-44: Pell Norm Comparison

Status: draft-started
Claim stage: comparative norm-equation draft, not publication-ready

## 1. Why Compare Norms

ROOT-39 showed that the `sqrt(2)` convergents satisfy:

```text
x^2 - 2y^2 = +/-1
```

ROOT-40 and ROOT-41 widened the continued-fraction branch to include
`sqrt(3)` and `sqrt(5)`.

ROOT-44 asks what happens when those rows are read through the same norm lens.

## 2. Shared Form

For `Q(sqrt(D))`, the norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

This formula is shared. The values it produces for convergents are not always
the same.

## 3. Status Map

![Pell norm comparison](figures/pell-norm-comparison.svg)

| Root | Convergent | Norm value |
|---|---:|---:|
| `sqrt(2)` | `1/1` | `-1` |
| `sqrt(2)` | `3/2` | `1` |
| `sqrt(2)` | `7/5` | `-1` |
| `sqrt(2)` | `17/12` | `1` |
| `sqrt(3)` | `1/1` | `-2` |
| `sqrt(3)` | `2/1` | `1` |
| `sqrt(3)` | `5/3` | `-2` |
| `sqrt(3)` | `7/4` | `1` |
| `sqrt(5)` | `2/1` | `-1` |
| `sqrt(5)` | `9/4` | `1` |
| `sqrt(5)` | `38/17` | `-1` |
| `sqrt(5)` | `161/72` | `1` |

## 4. What the Table Shows

The common lesson:

```text
continued-fraction convergents make x^2 - D y^2 small
```

The case-specific lesson:

- `D = 2` alternates between `-1` and `1` in these rows;
- `D = 3` alternates between `-2` and `1` in these rows;
- `D = 5` alternates between `-1` and `1` in these rows.

This is why ROOT should speak carefully. Pell-style norm equations organize
the approximation rows, but the exact signs and constants depend on the
quadratic field.

## 5. Why This Matters

ROOT is building a habit:

- start with an exact root;
- construct or represent it geometrically;
- approximate it through continued fractions;
- read the approximations through a quadratic-field norm.

That habit is powerful only if the cases are not flattened. `sqrt(3)` reminds
ROOT that the same framework can produce different local behavior.

## 6. What ROOT Will Not Say

ROOT-44 does not say:

- every convergent solves `x^2 - D y^2 = +/-1`;
- every negative Pell equation has a solution;
- norm signs carry symbolic meaning;
- the comparison table proves the full Pell theory.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 7. Publication Gate

Before publication, ROOT-44 needs:

- a standard Pell-equation reference;
- a continued-fraction reference for convergent norm estimates;
- independent arithmetic verification of each row;
- a decision about whether generalized Pell equations need a separate packet.

## 8. Next Move

ROOT can now continue by:

1. adding a generalized Pell-equation scaffold;
2. building the reverse continued-fraction theorem direction; or
3. moving into complex roots from `Q(i)`.
