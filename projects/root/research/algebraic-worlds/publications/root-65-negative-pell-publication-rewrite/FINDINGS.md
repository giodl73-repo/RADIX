# ROOT-65 Findings

F-01. The negative Pell period-parity theorem can now be rewritten as a
publication-facing private draft in ROOT's period convention.

F-02. The theorem statement is:

```text
x^2 - D y^2 = -1 has integer solutions
iff
sqrt(D) has odd full-block continued-fraction period.
```

F-03. Bosma/Kraaikamp's Nijmegen continued-fractions notes strengthen the
available source check because they independently cover:

- solutions of `x^2 - d y^2 = +/-1` as convergents of `sqrt(d)`;
- the period form for `sqrt(d)`;
- parity placement for the `+1` and `-1` Pell branches.

F-04. The final public-release gate remains narrow and honest: ROOT still needs
a direct stable textbook check for the complete-quotient algebra and period
return facts.

F-05. Olds is now recorded as a bibliographic target, not as a checked theorem
source. That distinction matters.

F-06. ROOT-65 changes status from:

```text
structural theorem assembly
```

to:

```text
publication-facing draft, final release gated
```

## Boundaries

- B-01. ROOT-65 does not publish ROOT.
- B-02. ROOT-65 does not make ROOT-62 final public-release proof.
- B-03. ROOT-65 keeps MathWorld's index translation warning visible.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has learned enough to state the negative Pell parity theorem cleanly in
its own notation and source posture. The next useful work is not more examples:
it is either a direct textbook-source check or a polished final proof packet.
