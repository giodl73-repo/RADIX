# ROOT-46 Findings

F-01. In `Z[sqrt(D)]`, conjugation sends:

```text
x + y sqrt(D) -> x - y sqrt(D)
```

F-02. The norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

F-03. If `N(x + y sqrt(D)) = 1`, then:

```text
(x + y sqrt(D))^-1 = x - y sqrt(D)
```

F-04. If `N(x + y sqrt(D)) = -1`, then:

```text
(x + y sqrt(D))^-1 = -(x - y sqrt(D))
```

F-05. Multiplying an element of norm `N` by a unit of norm `1` preserves norm
`N`:

```text
N(alpha * u) = N(alpha)N(u) = N(alpha)
```

F-06. Small visible unit examples include:

```text
D = 2: 3 + 2 sqrt(2), norm 1
D = 3: 2 + 1 sqrt(3), norm 1
D = 5: 9 + 4 sqrt(5), norm 1
```

F-07. Norm-`-1` examples include:

```text
D = 2: 1 + 1 sqrt(2), norm -1
D = 5: 2 + 1 sqrt(5), norm -1
```

F-08. ROOT-46 does not classify fundamental units. It records the mechanism:
unit multiplication moves within a norm-equation branch.

## Boundaries

- B-01. ROOT-46 is a unit-generation scaffold, not a complete real-quadratic
  unit theorem.
- B-02. ROOT-46 works in `Z[sqrt(D)]` examples and does not resolve full
  ring-of-integers cases.
- B-03. ROOT-46 does not claim a smallest generator for every `D`.
- B-04. ROOT-46 does not assign symbolic meaning to units or norm signs.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has the mechanism behind Pell ladders: norm-`1` units preserve a
norm-equation branch, and powers of units generate structured families of
integer solutions.
