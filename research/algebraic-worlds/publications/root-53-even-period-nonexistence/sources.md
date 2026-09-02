# ROOT-53 Sources

Status: source ledger

## Internal Sources

| Source | Status | Use |
|---|---|---|
| ROOT-47, `research/algebraic-worlds/publications/root-47-negative-pell-obstructions/draft.md` | internal obstruction scaffold | Examples of blocked negative Pell branches. |
| ROOT-48, `research/algebraic-worlds/publications/root-48-negative-pell-period-parity/draft.md` | internal theorem scaffold | Full period-parity statement. |
| ROOT-49, `research/algebraic-worlds/publications/root-49-negative-pell-d-table/draft.md` | internal verified table | Even-period blocked sample rows. |
| ROOT-52, `research/algebraic-worlds/publications/root-52-period-endpoint-sign/draft.md` | internal endpoint scaffold | Endpoint sign formula and seed-producing direction. |

## Computation Source

`scripts/negative-pell-table.py` verifies the small sample table used by
ROOT-53.

## External Source Debt

ROOT-53 needs standard references before publication for:

- the full negative Pell period-parity theorem;
- the even-period nonexistence proof;
- the role of reduced complete quotients;
- the relation between best approximations and Pell solutions.

## Source Rule

ROOT-53 records the theorem direction and its role in the program. It should
not be cited as a finished nonexistence proof until the proof debt is closed.
