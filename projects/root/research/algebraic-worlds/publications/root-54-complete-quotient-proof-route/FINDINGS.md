# ROOT-54 Findings

F-01. The complete quotient form is:

```text
alpha_n = (sqrt(D) + P_n) / Q_n
```

F-02. The recurrence is:

```text
a_n = floor((a0 + P_n) / Q_n)
P_next = a_n Q_n - P_n
Q_next = (D - P_next^2) / Q_n
```

F-03. ROOT already has internal scaffolds for:

```text
finite complete-quotient states
convergent recurrence
determinant identity
convergent norm expression
one-period endpoint sign
```

F-04. The remaining proof debt for the full parity theorem is:

```text
reduced complete quotient normalization
period symmetry
endpoint sign from complete quotients
negative Pell solution -> odd period
even period -> no negative Pell solution
```

F-05. Endpoint sign proves the seed-producing direction:

```text
L odd -> x^2 - D y^2 = -1 has a seed
```

F-06. Even-period nonexistence requires the reverse pressure:

```text
x^2 - D y^2 = -1 has a solution -> L odd
```

F-07. ROOT-54 does not add a new theorem. It turns scattered proof debt into a
dependency map.

## Boundaries

- B-01. ROOT-54 is a proof-route scaffold, not a complete proof.
- B-02. ROOT-54 does not cite external references as already checked.
- B-03. ROOT-54 does not claim all complete-quotient lemmas are proved.
- B-04. ROOT-54 does not assign symbolic meaning to period symmetry, parity, or
  norm signs.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a clear proof-route map for the negative Pell parity theorem:
complete quotients supply the state machine, convergents supply norm
candidates, and the remaining work is a disciplined chain of endpoint and
nonexistence lemmas.
