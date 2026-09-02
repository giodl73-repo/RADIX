# ROOT-41 Findings

F-01. For `sqrt(3)`, begin with:

```text
sqrt(3) = 1 + (sqrt(3) - 1)
```

F-02. The first reciprocal is:

```text
1 / (sqrt(3) - 1) = (sqrt(3) + 1) / 2
```

Its integer part is `1`, leaving remainder:

```text
(sqrt(3) - 1) / 2
```

F-03. The next reciprocal is:

```text
2 / (sqrt(3) - 1) = sqrt(3) + 1
```

Its integer part is `2`, leaving remainder:

```text
sqrt(3) - 1
```

The original remainder has returned, so:

```text
sqrt(3) = [1; overline(1, 2)]
```

F-04. For `sqrt(5)`, begin with:

```text
sqrt(5) = 2 + (sqrt(5) - 2)
```

F-05. The reciprocal is:

```text
1 / (sqrt(5) - 2) = sqrt(5) + 2
```

Its integer part is `4`, leaving remainder:

```text
sqrt(5) - 2
```

The original remainder has returned, so:

```text
sqrt(5) = [2; overline(4)]
```

F-06. The first convergents are:

```text
sqrt(3): 1/1, 2/1, 5/3, 7/4, 19/11, 26/15
sqrt(5): 2/1, 9/4, 38/17, 161/72
```

## Boundaries

- B-01. ROOT-41 derives two examples; it does not prove the full theorem that
  all quadratic irrational continued fractions are eventually periodic.
- B-02. ROOT-41 does not claim cycle length carries symbolic meaning.
- B-03. ROOT-41 does not use decimal approximations.
- B-04. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has direct derivations for the two comparative cases left open by
ROOT-40. The repeated continued fractions come from exact remainder cycles, not
from numerical guesswork.
