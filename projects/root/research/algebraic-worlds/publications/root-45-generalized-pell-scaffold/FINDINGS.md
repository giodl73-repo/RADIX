# ROOT-45 Findings

F-01. The shared norm equation for a real quadratic field is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

F-02. Classical Pell uses:

```text
x^2 - D y^2 = 1
```

F-03. Negative Pell uses:

```text
x^2 - D y^2 = -1
```

F-04. Generalized Pell-style equations use:

```text
x^2 - D y^2 = N
```

for other integer values of `N`.

F-05. ROOT-44 shows why this separation matters:

```text
D = 2: early convergent norms alternate -1 and 1
D = 3: early convergent norms alternate -2 and 1
D = 5: early convergent norms alternate -1 and 1
```

F-06. Multiplication by a norm-`1` solution can preserve the right-hand side
`N`, because norms multiply.

F-07. Existence of solutions depends on `D`, `N`, and arithmetic conditions.
ROOT-45 does not classify existence.

## Boundaries

- B-01. ROOT-45 is an equation-family scaffold, not a complete Pell theory.
- B-02. ROOT-45 does not claim every `N` has a solution.
- B-03. ROOT-45 does not claim negative Pell is always solvable.
- B-04. ROOT-45 does not assign symbolic meaning to `1`, `-1`, or other norm
  values.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has the vocabulary to discuss Pell-style equations without flattening
them. The common object is the norm equation; the right-hand side controls a
family of different arithmetic problems.
