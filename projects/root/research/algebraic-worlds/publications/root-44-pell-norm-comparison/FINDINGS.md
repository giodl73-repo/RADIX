# ROOT-44 Findings

F-01. The shared norm form is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

F-02. For `D = 2`, the first convergents have norm:

```text
1/1 -> -1
3/2 -> 1
7/5 -> -1
17/12 -> 1
```

F-03. For `D = 3`, the first convergents have norm:

```text
1/1 -> -2
2/1 -> 1
5/3 -> -2
7/4 -> 1
```

F-04. For `D = 5`, the first convergents have norm:

```text
2/1 -> -1
9/4 -> 1
38/17 -> -1
161/72 -> 1
```

F-05. The comparison shows that small norm values are stable, but the exact
alternation pattern depends on `D`.

F-06. ROOT-39's `D = 2` pattern should not be generalized as if every square
root has the same `+/-1` alternation across all convergents.

## Boundaries

- B-01. ROOT-44 is a comparison packet, not a complete Pell-equation theorem.
- B-02. ROOT-44 does not claim every convergent solves `x^2 - D y^2 = +/-1`.
- B-03. ROOT-44 does not assign symbolic meaning to norm signs.
- B-04. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

The norm form unifies the continued-fraction examples, but it does not erase
their differences. ROOT can now compare square-root approximations through a
single algebraic lens without flattening the cases.
