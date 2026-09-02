# ROOT-47: Negative Pell Obstructions

Status: draft-started
Claim stage: obstruction scaffold, not publication-ready

## 1. Why Failure Matters

ROOT-46 explained how norm-`1` units generate solution ladders. But that
mechanism starts only after a branch has at least one point.

For the negative Pell branch:

```text
x^2 - D y^2 = -1
```

there may be no first point.

ROOT-47 records that obstruction.

## 2. The Branch

In the visible order:

```text
Z[sqrt(D)] = {x + y sqrt(D) : x, y in Z}
```

the norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

So negative Pell asks whether there is an element with norm `-1`.

If such an element exists, multiplying by norm-`1` units can generate more
points on the same branch.

If no such element exists, the unit ladder has no seed on that branch.

## 3. Status Map

![Negative Pell obstructions](figures/negative-pell-obstructions.svg)

The operational distinction is:

```text
seed solution exists -> unit ladder can move
seed solution absent -> unit action has no point to move
```

## 4. Live Rows

For `D = 2`:

```text
1^2 - 2(1^2) = -1
```

so `1 + sqrt(2)` is a norm-`-1` unit.

For `D = 5`:

```text
2^2 - 5(1^2) = -1
```

so `2 + sqrt(5)` is a norm-`-1` unit in `Z[sqrt(5)]`.

These rows are enough to show that negative Pell can be live.

## 5. Blocked Rows by Congruence

For `D = 3`, suppose:

```text
x^2 - 3y^2 = -1
```

Reducing modulo `3` gives:

```text
x^2 == -1 mod 3
```

But squares modulo `3` are only:

```text
0, 1
```

So the branch is blocked.

For `D = 7`, suppose:

```text
x^2 - 7y^2 = -1
```

Reducing modulo `7` gives:

```text
x^2 == -1 mod 7
```

But squares modulo `7` are only:

```text
0, 1, 2, 4
```

So this branch is blocked too.

These are local obstructions: a congruence condition prevents any integer
solution.

## 6. Period Parity Gate

The broader classical criterion is that negative Pell solvability is linked to
the parity of the continued-fraction period for `sqrt(D)`.

ROOT has already built the forward square-root periodicity scaffold in ROOT-43.
ROOT-47 does not yet prove the negative-Pell parity theorem. It records the
target and keeps it source-gated.

This matters because ROOT should not infer global solvability from a few early
convergents.

## 7. What This Teaches ROOT

The deeper structure now has three layers:

1. the norm equation names the branch;
2. a seed solution says the branch is nonempty;
3. a norm-`1` unit generates motion along the branch.

ROOT-46 covered layer `3`. ROOT-47 adds the missing guardrail at layer `2`.

## 8. Boundary

ROOT-47 does not say:

- negative Pell is usually solvable;
- negative Pell is usually impossible;
- every obstruction is visible from one congruence;
- period parity has been proved here;
- failure or success carries symbolic meaning.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 9. Publication Gate

Before publication, ROOT-47 needs:

- a standard source for negative Pell;
- a source or proof for the period-parity criterion;
- a broader table separating live, locally obstructed, and undecided examples;
- consistency review against ROOT-38 through ROOT-46 notation.

## 10. Next Move

ROOT can now continue by:

1. building a broader unit and negative-Pell status table for more `D`;
2. writing the period-parity theorem scaffold;
3. adding complex roots from `Q(i)`; or
4. returning to constructibility with angle trisection.
