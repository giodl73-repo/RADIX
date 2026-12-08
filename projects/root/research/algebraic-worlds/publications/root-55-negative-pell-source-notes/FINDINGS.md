# ROOT-55 Findings

F-01. The negative Pell period-parity theorem is source-sensitive because
different references index the repeated continued-fraction block differently.

F-02. ROOT's convention counts the closing `2a0` term inside the period:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

F-03. Under ROOT's convention, the theorem target remains:

```text
L odd  -> x^2 - D y^2 = -1 has solutions
L even -> x^2 - D y^2 = -1 has no solutions
```

F-04. MathWorld supports continued-fraction recurrence formulas and Pell norm
identities, but its negative-Pell parity statement uses an `r` convention where
the final `2a0` is outside the indexed pre-closing sequence. Its `r even`
statement therefore translates to ROOT's `L odd` statement.

F-05. Ikenaga gives the cleanest currently checked external theorem statement
for ROOT's working convention: even period blocks negative Pell, while odd
period produces negative-Pell convergents at the prescribed positions.

F-06. Chiang et al. 2018 confirms that simple continued-fraction period length
is one of the established criteria for negative Pell solvability and supplies
modern peer-reviewed context.

F-07. Lenstra 2002 is useful as general Pell context, but ROOT-55 does not use
it as the exact source for the parity theorem.

F-08. ROOT-55 turns source debt into source custody. It does not complete the
proof of the negative Pell parity theorem.

## Boundaries

- B-01. ROOT-55 is a source-custody packet, not a theorem proof.
- B-02. Indexing conventions must be carried with every parity citation.
- B-03. Online mathematical references are treated as orientation and formula
  cross-checks unless a later packet promotes them with stronger support.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT now has a disciplined source map for the negative Pell parity theorem:
MathWorld for formula cross-checking with indexing warnings, Ikenaga for
theorem orientation, Chiang et al. for peer-reviewed modern context, and Lenstra
for broader Pell background.
