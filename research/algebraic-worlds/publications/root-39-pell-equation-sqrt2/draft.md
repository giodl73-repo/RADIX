# ROOT-39: Pell Equation for sqrt(2)

Status: draft-started
Claim stage: norm-equation draft, not publication-ready

## 1. Why Pell Comes Next

ROOT-38 found that the continued-fraction convergents for `sqrt(2)` satisfy:

```text
x^2 - 2y^2 = 1
```

or:

```text
x^2 - 2y^2 = -1
```

ROOT-37 explains why this expression matters. It is the norm form in the
quadratic field `Q(sqrt(2))`.

## 2. Norm Form

In `Q(sqrt(2))`, conjugation sends:

```text
x + y sqrt(2) -> x - y sqrt(2)
```

The norm multiplies an element by its conjugate:

```text
N(x + y sqrt(2)) = (x + y sqrt(2))(x - y sqrt(2))
N(x + y sqrt(2)) = x^2 - 2y^2
```

So the Pell equations:

```text
x^2 - 2y^2 = 1
x^2 - 2y^2 = -1
```

are norm equations.

## 3. Status Map

![Pell equation for sqrt(2)](figures/pell-equation-sqrt2.svg)

The generator for the first ladder is:

```text
1 + sqrt(2)
```

Its norm is:

```text
1^2 - 2 * 1^2 = -1
```

## 4. The Coefficient Ladder

Powers of `1 + sqrt(2)` produce:

```text
(1 + sqrt(2))^1 = 1 + 1 sqrt(2)
(1 + sqrt(2))^2 = 3 + 2 sqrt(2)
(1 + sqrt(2))^3 = 7 + 5 sqrt(2)
(1 + sqrt(2))^4 = 17 + 12 sqrt(2)
(1 + sqrt(2))^5 = 41 + 29 sqrt(2)
(1 + sqrt(2))^6 = 99 + 70 sqrt(2)
```

The coefficient ratios are:

```text
1/1, 3/2, 7/5, 17/12, 41/29, 99/70
```

These are the same convergents ROOT-38 recorded.

## 5. Why the Signs Alternate

Norms multiply:

```text
N(ab) = N(a)N(b)
```

Since:

```text
N(1 + sqrt(2)) = -1
```

the powers satisfy:

```text
N((1 + sqrt(2))^n) = (-1)^n
```

Therefore, if:

```text
(1 + sqrt(2))^n = x_n + y_n sqrt(2)
```

then:

```text
x_n^2 - 2y_n^2 = (-1)^n
```

## 6. What This Teaches ROOT

ROOT can now connect three surfaces:

- geometry: `sqrt(2)` is a square diagonal;
- approximation: continued fractions give convergents;
- algebra: convergents are coefficients in a norm equation.

The root is not being replaced by approximations. The approximations are
organized by the algebra of the root.

## 7. What ROOT Will Not Say

ROOT-39 does not say:

- all Pell equations have the same generator;
- recurrence has hidden symbolic force;
- near-square patterns are evidence of non-mathematical meaning;
- approximation is more fundamental than the exact root.

## 8. Publication Gate

Before publication, ROOT-39 needs:

- a standard Pell-equation reference;
- a proof-expansion pass for norm multiplicativity;
- a source note connecting continued fractions to Pell solutions;
- a clear statement of what is special to `D = 2`.

## 9. Next Move

ROOT can now continue in two directions:

1. compare continued fractions for `sqrt(3)`, `sqrt(5)`, and other roots; or
2. develop real quadratic fields and units more generally.
