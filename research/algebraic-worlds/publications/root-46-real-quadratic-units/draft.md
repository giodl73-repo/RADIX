# ROOT-46: Real Quadratic Units

Status: draft-started
Claim stage: unit-generation scaffold, not publication-ready

## 1. Why Units Come Next

ROOT-45 separated Pell-style equations into branches:

```text
x^2 - D y^2 = 1
x^2 - D y^2 = -1
x^2 - D y^2 = N
```

It also named the key mechanism: multiplying by a norm-`1` element keeps the
right-hand side fixed.

ROOT-46 makes that mechanism visible.

## 2. Norm and Inverse

Work in the visible order:

```text
Z[sqrt(D)] = {x + y sqrt(D) : x, y in Z}
```

Conjugation sends:

```text
x + y sqrt(D) -> x - y sqrt(D)
```

The norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

If this norm is `1`, then the inverse is the conjugate:

```text
(x + y sqrt(D))^-1 = x - y sqrt(D)
```

If this norm is `-1`, the inverse is the negative conjugate:

```text
(x + y sqrt(D))^-1 = -(x - y sqrt(D))
```

That is why norm `1` and norm `-1` elements behave as units in these examples.

## 3. Status Map

![Real quadratic units](figures/real-quadratic-units.svg)

The key action is:

```text
alpha has norm N
u has norm 1
alpha * u has norm N
```

because:

```text
N(alpha * u) = N(alpha)N(u)
```

## 4. Small Unit Rows

The examples ROOT has already touched include:

| Case | Unit example | Norm |
|---|---|---:|
| `D = 2` | `3 + 2 sqrt(2)` | `1` |
| `D = 3` | `2 + sqrt(3)` | `1` |
| `D = 5` | `9 + 4 sqrt(5)` | `1` |

There are also norm-`-1` examples:

| Case | Unit example | Norm |
|---|---|---:|
| `D = 2` | `1 + sqrt(2)` | `-1` |
| `D = 5` | `2 + sqrt(5)` | `-1` |

These rows are examples, not a classification of all real quadratic units.

## 5. Solution Ladders

Suppose:

```text
x^2 - D y^2 = N
```

and suppose:

```text
u = r + s sqrt(D)
```

has norm `1`.

Then multiplying:

```text
(x + y sqrt(D))u
```

produces a new element whose norm is still `N`.

This is the algebraic reason Pell-style solutions come in ladders. Once ROOT
has one solution on a branch and a norm-`1` unit, it can generate more solutions
on the same branch.

## 6. Ring-of-Integers Gate

ROOT-46 deliberately works in `Z[sqrt(D)]` examples. For some `D`, the full ring
of integers is larger than this visible order. That nuance matters for
publication and for any claim about fundamental units.

So ROOT-46 does not claim:

- the listed units are fundamental units in every relevant ring;
- `Z[sqrt(D)]` always equals the full ring of integers;
- every Pell-style equation has a solution;
- all solution generation has been classified.

## 7. Boundary

ROOT-46 does not assign symbolic meaning to units, signs, generators, or
ladders. It does not rank fields by unit size or solvability.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-46 needs:

- a source for real quadratic units;
- a source for orders and rings of integers;
- proof expansion for norm multiplicativity;
- a clear definition of fundamental unit before using that phrase.

## 9. Next Move

ROOT can now continue by:

1. adding negative Pell failure examples;
2. creating a real-quadratic unit table for more `D` values;
3. writing the reverse continued-fraction theorem scaffold; or
4. moving into complex roots from `Q(i)`.
