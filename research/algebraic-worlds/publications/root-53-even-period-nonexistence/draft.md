# ROOT-53: Even Period Nonexistence

Status: draft-started
Claim stage: theorem-direction scaffold, not publication-ready

## 1. Why This Slice Matters

ROOT-52 gave the seed-producing half of the negative Pell parity mechanism:

```text
L odd -> endpoint norm -1
```

That direction is constructive. It gives a visible seed.

The even-period direction is different. It says absence:

```text
L even -> no integer solution to x^2 - D y^2 = -1
```

ROOT-53 records that as the nonexistence half of the theorem.

## 2. Endpoint Is Not Enough

ROOT-52 says:

```text
p_{L-1}^2 - D q_{L-1}^2 = (-1)^L
```

So when `L` is even, the first-period endpoint has norm `1`.

That fact is useful, but it is not enough by itself. It only checks one
distinguished convergent. To prove the negative branch is empty, ROOT must rule
out all integer pairs:

```text
(x, y)
```

with:

```text
x^2 - D y^2 = -1
```

That is why ROOT-53 keeps the full argument proof-gated.

## 3. Status Map

![Even period nonexistence](figures/even-period-nonexistence.svg)

The useful distinction is:

```text
endpoint norm 1 -> one checked convergent
no -1 branch -> global theorem direction
```

## 4. Contrapositive Form

The even-period direction can be read as the contrapositive:

```text
if x^2 - D y^2 = -1 has an integer solution, then L is odd
```

This is the form ROOT needs for proof planning. A negative Pell solution would
force the continued-fraction period to be odd.

## 5. Sample Rows

ROOT-49's even-period rows include:

| D | L | Endpoint convergent | Endpoint norm | Negative Pell status |
|---:|---:|---|---:|---|
| `3` | `2` | `2/1` | `1` | blocked |
| `7` | `4` | `8/3` | `1` | blocked |
| `19` | `6` | `170/39` | `1` | blocked |

The full even-period sample set in ROOT-49 is:

```text
D = 3, 6, 7, 8, 11, 12, 14, 15, 18, 19, 20, 21, 22, 23, 24, 27, 28, 30
```

The table supports the theorem direction as sample evidence. It does not
replace the theorem proof.

## 6. Proof Gate

A publication proof must connect:

```text
integer solution -> continued-fraction period structure
```

not merely:

```text
period endpoint -> endpoint norm
```

That proof will need standard continued-fraction facts about best
approximations, reduced complete quotients, and period symmetry.

ROOT-53 names the missing bridge so later work does not confuse evidence,
endpoint calculation, and theorem.

## 7. What This Adds to ROOT

The negative Pell sequence now has a clean division:

1. ROOT-47: examples show some branches are live and some are blocked;
2. ROOT-48: period parity states the global criterion;
3. ROOT-49: a small verified table tests the criterion;
4. ROOT-50: a script makes the table reproducible;
5. ROOT-51: convergents become Pell norm candidates;
6. ROOT-52: odd endpoints produce norm `-1` seeds;
7. ROOT-53: even periods require a global nonexistence proof.

This is the right pressure point for the eventual theorem proof.

## 8. Boundary

ROOT-53 does not say:

- endpoint norm `1` alone proves no negative Pell solution exists;
- the full nonexistence theorem is proved here;
- local modular obstruction checks are obsolete;
- even period has symbolic or aesthetic meaning;
- absence encodes natural-form claims.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 9. Publication Gate

Before publication, ROOT-53 needs:

- a standard source for the negative Pell parity theorem;
- a proof of the contrapositive direction;
- notation alignment with ROOT-43 through ROOT-52;
- a decision on whether to present this as a standalone appendix or fold it
  into ROOT-48.

## 10. Next Move

ROOT can now continue by:

1. writing the complete-quotient proof route for the full parity theorem;
2. expanding the generated table range;
3. building a real-quadratic unit table; or
4. opening complex quadratic roots from `Q(i)`.
