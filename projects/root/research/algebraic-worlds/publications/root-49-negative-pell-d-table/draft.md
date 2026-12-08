# ROOT-49: Negative Pell D Table

Status: draft-started
Claim stage: verified sample table, not publication-ready

## 1. Why a Table Comes Next

ROOT-48 stated the period-parity scaffold:

```text
x^2 - D y^2 = -1 is solvable iff the period length of sqrt(D) is odd
```

ROOT-49 tests that scaffold across small nonsquare values of `D`.

The purpose is not to prove the theorem. The purpose is to build a checked
ledger that shows how the theorem behaves in practice.

## 2. Method

For each nonsquare `D` from `2` through `30`, compute the continued-fraction
period block for `sqrt(D)`, record its length, and mark the parity.

When the period length is odd, record a visible seed solution:

```text
x^2 - D y^2 = -1
```

When the period length is even, mark the negative Pell branch blocked by the
ROOT-48 parity criterion.

## 3. Status Map

![Negative Pell D table](figures/negative-pell-d-table.svg)

The table is sample evidence:

```text
computed period -> parity -> negative Pell status
```

It is not a substitute for the proof appendix.

## 4. Verified Rows

| D | Period block | Length | Parity | Negative Pell status | Seed |
|---:|---|---:|---|---|---|
| `2` | `[2]` | `1` | odd | live | `(1, 1)` |
| `3` | `[1, 2]` | `2` | even | blocked | none |
| `5` | `[4]` | `1` | odd | live | `(2, 1)` |
| `6` | `[2, 4]` | `2` | even | blocked | none |
| `7` | `[1, 1, 1, 4]` | `4` | even | blocked | none |
| `8` | `[1, 4]` | `2` | even | blocked | none |
| `10` | `[6]` | `1` | odd | live | `(3, 1)` |
| `11` | `[3, 6]` | `2` | even | blocked | none |
| `12` | `[2, 6]` | `2` | even | blocked | none |
| `13` | `[1, 1, 1, 1, 6]` | `5` | odd | live | `(18, 5)` |
| `14` | `[1, 2, 1, 6]` | `4` | even | blocked | none |
| `15` | `[1, 6]` | `2` | even | blocked | none |
| `17` | `[8]` | `1` | odd | live | `(4, 1)` |
| `18` | `[4, 8]` | `2` | even | blocked | none |
| `19` | `[2, 1, 3, 1, 2, 8]` | `6` | even | blocked | none |
| `20` | `[2, 8]` | `2` | even | blocked | none |
| `21` | `[1, 1, 2, 1, 1, 8]` | `6` | even | blocked | none |
| `22` | `[1, 2, 4, 2, 1, 8]` | `6` | even | blocked | none |
| `23` | `[1, 3, 1, 8]` | `4` | even | blocked | none |
| `24` | `[1, 8]` | `2` | even | blocked | none |
| `26` | `[10]` | `1` | odd | live | `(5, 1)` |
| `27` | `[5, 10]` | `2` | even | blocked | none |
| `28` | `[3, 2, 3, 10]` | `4` | even | blocked | none |
| `29` | `[2, 1, 1, 2, 10]` | `5` | odd | live | `(70, 13)` |
| `30` | `[2, 10]` | `2` | even | blocked | none |

## 5. Witness Check

For the live rows:

```text
1^2 - 2(1^2) = -1
2^2 - 5(1^2) = -1
3^2 - 10(1^2) = -1
18^2 - 13(5^2) = -1
4^2 - 17(1^2) = -1
5^2 - 26(1^2) = -1
70^2 - 29(13^2) = -1
```

The `D = 29` row is the most useful warning in this table. A small root can
have a seed that is not visually tiny.

## 6. What This Teaches ROOT

ROOT now has four separate objects that should not be collapsed:

1. the continued-fraction period;
2. the parity of that period;
3. the existence of a negative Pell seed;
4. the unit ladder generated after a seed exists.

That separation keeps the research from treating repeated patterns as proof by
inspection.

## 7. Boundary

ROOT-49 does not say:

- this table proves the parity theorem;
- the sampled range represents all `D`;
- generalized Pell equations follow the same branch rule;
- large seeds are more meaningful than small seeds;
- odd/even period behavior carries symbolic force.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-49 needs:

- a reproducible script checked into the repo or a formal computation appendix;
- a standard source for the parity theorem;
- a larger table with clear squarefree-reduction handling;
- independent review of period blocks and witness rows.

## 9. Next Move

ROOT can now continue by:

1. adding a reproducible computation script for the table;
2. writing the convergent norm identity proof appendix;
3. building a unit table alongside negative Pell status; or
4. opening complex quadratic roots from `Q(i)`.
