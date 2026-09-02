# ROOT-50 Sources

Status: source ledger

## Internal Sources

| Source | Status | Use |
|---|---|---|
| ROOT-43, `research/algebraic-worlds/publications/root-43-square-root-periodicity-proof/draft.md` | internal proof scaffold | Complete-quotient recurrence and period closure. |
| ROOT-48, `research/algebraic-worlds/publications/root-48-negative-pell-period-parity/draft.md` | internal theorem scaffold | Period-parity interpretation of negative Pell status. |
| ROOT-49, `research/algebraic-worlds/publications/root-49-negative-pell-d-table/draft.md` | internal verified table | Expected rows checked by the script. |

## Computation Source

`scripts/negative-pell-table.py` is the reproducible computation artifact for
the `D = 2..30` table.

Run:

```powershell
python scripts/negative-pell-table.py --check
```

to validate the table.

## External Source Debt

ROOT-50 still depends on future source work for the period-parity theorem and
for publication-grade proof of the continued-fraction identities.

## Source Rule

The script can validate the sample table. It cannot replace theorem proof,
external citation, or mathematical review.
