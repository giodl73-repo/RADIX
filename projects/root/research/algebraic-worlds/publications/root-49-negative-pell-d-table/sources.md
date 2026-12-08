# ROOT-49 Sources

Status: source ledger

## Internal Sources

| Source | Status | Use |
|---|---|---|
| ROOT-47, `research/algebraic-worlds/publications/root-47-negative-pell-obstructions/draft.md` | internal obstruction scaffold | Live and blocked negative Pell branch examples. |
| ROOT-48, `research/algebraic-worlds/publications/root-48-negative-pell-period-parity/draft.md` | internal theorem scaffold | Period-parity criterion and sample rows. |

## Computation Source

The `D = 2..30` table was generated from the standard square-root
continued-fraction recurrence:

```text
m_next = d a - m
d_next = (D - m_next^2) / d
a_next = floor((a0 + m_next) / d_next)
```

The process stops when `a_next = 2a0`, which closes the period for `sqrt(D)`.

## External Source Debt

ROOT-49 still depends on future source work for:

- the theorem proving that odd period is equivalent to negative Pell
  solvability;
- indexing conventions for period endpoints;
- a publication-grade computational appendix.

## Source Rule

ROOT-49 can be used as checked internal evidence and as a table-building
prototype. It is not a proof substitute.
