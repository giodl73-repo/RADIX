# ROOT-69 Plan: Negative Pell Proof Completion

Status: draft-started

## Question

Can ROOT prove the negative Pell period-parity theorem internally rather than
leaning on a source citation as the main support?

## Theorem Target

For positive nonsquare integer `D`, let:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

with `L` the full repeated-block period. Then:

```text
x^2 - D y^2 = -1 has integer solutions iff L is odd.
```

## Proof Tasks

1. Prove the complete-quotient recurrence for `P_k,Q_k`.
2. Prove the convergent determinant identity.
3. Prove the complete-quotient norm identity.
4. Prove period return and endpoint sign.
5. Prove that a negative Pell solution is a convergent.
6. Prove that `Q_k = 1` occurs only at period-return indices.
7. Assemble the odd-period and reverse directions.

## Null Result

If the proof cannot be completed in one pass, record the precise missing lemma
instead of promoting the theorem to public-release-ready.

## Roles

- Mathematical Custodian: reject hidden citation dependence.
- Source Custodian: keep Mollin/Srinivasan as an external check, not a
  substitute proof.
- Geometric Builder: defer diagrams until the algebraic proof is stable.
- Biological Caution Editor: confirm no biological analogy is introduced.
- Symbolic Boundary Editor: confirm no symbolic reading is introduced.
