# ROOT-38 Findings

F-01. The square root `sqrt(2)` satisfies:

```text
sqrt(2) = 1 + (sqrt(2) - 1)
```

and:

```text
sqrt(2) - 1 = 1 / (sqrt(2) + 1)
```

F-02. Therefore:

```text
sqrt(2) = 1 + 1 / (1 + sqrt(2))
```

Repeating the same substitution gives:

```text
sqrt(2) = [1; 2, 2, 2, ...]
```

F-03. The first convergents are:

```text
1/1, 3/2, 7/5, 17/12, 41/29, 99/70
```

F-04. These fractions alternate around `sqrt(2)` and satisfy:

```text
x^2 - 2y^2 = 1
```

or:

```text
x^2 - 2y^2 = -1
```

F-05. The recurrence:

```text
x_next = x + 2y
y_next = x + y
```

generates the next convergent numerator and denominator from the previous one.

## Boundaries

- B-01. ROOT-38 is an approximation-structure draft, not a full continued
  fraction textbook.
- B-02. ROOT-38 does not replace exact roots with decimal approximations.
- B-03. ROOT-38 does not claim all irrational approximations are periodic.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

Continued fractions give ROOT a disciplined way to approximate an exact root.
For `sqrt(2)`, the approximation structure repeats because the root remains
inside a quadratic algebraic world.
