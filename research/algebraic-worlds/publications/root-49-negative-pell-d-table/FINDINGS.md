# ROOT-49 Findings

F-01. The sampled range is nonsquare `D = 2..30`.

F-02. Odd-period rows in this range are:

```text
D = 2, 5, 10, 13, 17, 26, 29
```

F-03. Each odd-period row has a recorded seed solution to:

```text
x^2 - D y^2 = -1
```

F-04. Even-period rows in this range are:

```text
D = 3, 6, 7, 8, 11, 12, 14, 15, 18, 19, 20, 21, 22, 23, 24, 27, 28, 30
```

F-05. The table preserves the distinction between:

```text
period parity theorem scaffold
verified sample evidence
publication proof
```

F-06. The largest sampled witness in this table is for `D = 29`:

```text
70^2 - 29(13^2) = -1
```

This shows why a computation ledger is useful: small `D` does not always mean a
tiny seed.

F-07. The table strengthens ROOT-48's claim discipline by showing many checked
rows without pretending the sample is the theorem.

## Boundaries

- B-01. ROOT-49 is a verified sample table, not a proof of the period-parity
  theorem.
- B-02. ROOT-49 does not claim the sampled range is representative of all `D`.
- B-03. ROOT-49 does not resolve generalized Pell equations.
- B-04. ROOT-49 does not assign symbolic meaning to odd/even period behavior.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a small verified negative-Pell table: every sampled odd-period row
has a seed, and every sampled even-period row is marked blocked by the ROOT-48
criterion.
