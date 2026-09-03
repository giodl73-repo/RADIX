# ROOT-58 Findings

F-01. The reverse direction can be attacked internally by choosing the least
positive solution to:

```text
x^2 - D y^2 = -1.
```

F-02. The norm equation immediately creates strong approximation pressure:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D))).
```

F-03. That approximation pressure suggests `x / y` should be a continued-
fraction convergent, but ROOT still needs the standard convergent criterion
proved or cited.

F-04. A convergent result alone does not finish the theorem. ROOT must also
show that the least negative-norm unit occurs at the correct period endpoint.

F-05. Once endpoint placement is proved, ROOT-56 supplies the final parity
step:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

F-06. The remaining internal proof route is:

```text
least negative unit
-> strong approximation
-> convergent
-> period endpoint
-> norm sign
-> odd period
```

F-07. The theorem should remain source-gated until the convergent and endpoint
placement lemmas are closed.

## Boundaries

- B-01. ROOT-58 is a least-unit proof route, not a completed proof.
- B-02. The Stark source target remains active.
- B-03. More examples do not solve the reverse theorem gate.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has a stronger internal path for the hard direction, but the decisive
missing work is now named: prove that the least negative unit is a period
endpoint convergent.
