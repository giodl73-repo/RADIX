# ROOT-50 Findings

F-01. `scripts/negative-pell-table.py` regenerates the nonsquare `D = 2..30`
table from ROOT-49.

F-02. The script uses the standard square-root continued-fraction recurrence:

```text
m_next = d a - m
d_next = (D - m_next^2) / d
a_next = floor((a0 + m_next) / d_next)
```

F-03. The period closes when:

```text
a_next = 2a0
```

F-04. The script emits Markdown rows by default.

F-05. The script's `--check` mode compares generated rows with the ROOT-49
table and verifies that every live-row witness satisfies:

```text
x^2 - D y^2 = -1
```

F-06. The script has no third-party dependencies.

F-07. This improves reproducibility but does not prove the period-parity
theorem.

## Boundaries

- B-01. ROOT-50 is a computation reproducibility scaffold, not a theorem proof.
- B-02. ROOT-50 does not certify arbitrary large `D` ranges.
- B-03. ROOT-50 does not resolve generalized Pell equations.
- B-04. ROOT-50 does not assign symbolic meaning to computed parity rows.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a reproducible generator and checker for the ROOT-49 negative Pell
sample table.
