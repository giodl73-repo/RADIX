# ROOT-47 Findings

F-01. The negative Pell equation is:

```text
x^2 - D y^2 = -1
```

F-02. In norm language, it asks for an integer element of norm `-1` in the
visible order `Z[sqrt(D)]`.

F-03. A norm-`1` unit can generate more solutions only after at least one
solution on the branch is known.

F-04. For `D = 2`, the branch is live:

```text
1^2 - 2(1^2) = -1
```

F-05. For `D = 5`, the branch is live:

```text
2^2 - 5(1^2) = -1
```

F-06. For `D = 3`, the branch is obstructed modulo `3`. If:

```text
x^2 - 3y^2 = -1
```

then:

```text
x^2 == -1 mod 3
```

but the square residues modulo `3` are `0` and `1`.

F-07. For `D = 7`, the branch is obstructed modulo `7`. If:

```text
x^2 - 7y^2 = -1
```

then:

```text
x^2 == -1 mod 7
```

but the square residues modulo `7` are `0`, `1`, `2`, and `4`.

F-08. The standard theorem connecting negative Pell solvability to the parity
of the continued-fraction period of `sqrt(D)` remains source-gated here.

## Boundaries

- B-01. ROOT-47 does not classify negative Pell solvability for all `D`.
- B-02. ROOT-47 uses modular obstruction examples, not a full theorem proof.
- B-03. ROOT-47 does not claim that every failure is visible from the same
  simple modulus.
- B-04. ROOT-47 does not rank roots, fields, or branches by symbolic meaning.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a guardrail against overgeneralizing Pell ladders: unit action
generates motion on a branch, but it does not create the first point on an
empty negative Pell branch.
