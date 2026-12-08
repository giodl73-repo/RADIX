# ROOT-39 Findings

F-01. In `Q(sqrt(2))`, conjugation sends:

```text
x + y sqrt(2) -> x - y sqrt(2)
```

F-02. The norm is:

```text
N(x + y sqrt(2)) = (x + y sqrt(2))(x - y sqrt(2))
N(x + y sqrt(2)) = x^2 - 2y^2
```

F-03. The element `1 + sqrt(2)` has norm:

```text
1^2 - 2 * 1^2 = -1
```

F-04. Powers of `1 + sqrt(2)` generate integer pairs:

```text
(1 + sqrt(2))^1 = 1 + 1 sqrt(2)
(1 + sqrt(2))^2 = 3 + 2 sqrt(2)
(1 + sqrt(2))^3 = 7 + 5 sqrt(2)
(1 + sqrt(2))^4 = 17 + 12 sqrt(2)
(1 + sqrt(2))^5 = 41 + 29 sqrt(2)
(1 + sqrt(2))^6 = 99 + 70 sqrt(2)
```

F-05. The coefficient ratios are the ROOT-38 convergents:

```text
1/1, 3/2, 7/5, 17/12, 41/29, 99/70
```

F-06. Norm multiplicativity explains the alternating Pell signs:

```text
N((1 + sqrt(2))^n) = (-1)^n
```

so:

```text
x_n^2 - 2y_n^2 = (-1)^n
```

## Boundaries

- B-01. ROOT-39 is a norm-equation draft, not a complete Pell-equation theory.
- B-02. ROOT-39 does not claim every Pell equation behaves like `D = 2`.
- B-03. ROOT-39 does not treat recurrence as mystical pattern.
- B-04. No symbolic, biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

The `sqrt(2)` convergents are not merely good fractions. They are coefficients
of powers of a unit-like element in `Q(sqrt(2))`, and their error structure is
measured by the norm equation `x^2 - 2y^2 = +/-1`.
