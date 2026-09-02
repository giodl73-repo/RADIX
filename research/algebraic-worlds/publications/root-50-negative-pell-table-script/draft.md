# ROOT-50: Negative Pell Table Script

Status: draft-started
Claim stage: reproducibility scaffold, not publication-ready

## 1. Why a Script Comes Next

ROOT-49 added a checked table for nonsquare:

```text
D = 2..30
```

But a table is only as strong as its reproducibility path. ROOT-50 turns the
table generator into a repo artifact:

```text
scripts/negative-pell-table.py
```

The point is practical: rerun the computation, print the Markdown rows, and
check the expected table.

## 2. What the Script Does

The script:

1. skips square values of `D`;
2. computes the continued-fraction period block for `sqrt(D)`;
3. records period length and parity;
4. records a negative Pell seed when odd parity produces one;
5. validates the ROOT-49 rows in `--check` mode.

## 3. Status Map

![Negative Pell table script](figures/negative-pell-table-script.svg)

The loop is:

```text
script -> generated rows -> ROOT-49 table -> check passed
```

## 4. Validation Command

Run:

```powershell
python scripts/negative-pell-table.py --check
```

Expected output:

```text
negative-pell-table check passed
```

Without `--check`, the script prints the Markdown table rows.

## 5. What It Does Not Prove

The script verifies the small table against the implemented recurrence and
witness checks. It does not prove:

- the negative Pell period-parity theorem;
- the complete-quotient recurrence;
- the convergent norm identity;
- behavior for every `D`.

Those proof obligations stay with ROOT-48 and future appendices.

## 6. Why This Helps

ROOT now has a repeatable distinction between:

```text
computed sample evidence
theorem scaffold
publication proof
```

That matters because the project is deliberately studying pattern without
letting pattern become proof.

## 7. Boundary

ROOT-50 does not assign symbolic meaning to generated rows, odd/even parity, or
seed size.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-50 needs:

- code review if the table range expands;
- a proof or citation for the recurrence and parity theorem;
- generated-output snapshot policy for any future table files;
- notation alignment with ROOT-43 through ROOT-49.

## 9. Next Move

ROOT can now continue by:

1. writing the convergent norm identity proof appendix;
2. expanding the table range with a generated data artifact;
3. building a unit table alongside negative Pell status; or
4. opening complex quadratic roots from `Q(i)`.
