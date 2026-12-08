# Complete-Quotient Source Custody

Status: draft source-custody packet
Owner: ROOT-63

## Thesis

The negative Pell period-parity theorem now has a visible proof architecture in
ROOT, but publication readiness depends on a smaller and sharper problem:
complete-quotient custody.

ROOT needs to know exactly where these facts enter:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
Q_L = 1 at period return
Q_k = 1 implies a period-return index
```

## Source Roles

MathWorld gives the clearest formula checkpoint. It records the standard
convergent recurrence, the auxiliary `P_n` and `Q_n` complete-quotient
quantities, and the norm identity linking convergents to `Q_(n+1)`.

Ikenaga gives the cleanest currently checked period-parity statement in the
same full-block convention ROOT uses:

```text
sqrt(d) = [a0; overline(a1, ..., a_(t-1), 2a0)]
```

Under that convention, even `t` blocks the negative Pell equation and odd `t`
produces negative-Pell solutions at the prescribed convergents.

Unger provides a proof-oriented period endpoint route and a source trail back
to C. D. Olds. The report is not the final authority ROOT wants for
publication, but it is useful for checking the shape of the proof appendix.

Chiang et al. gives contemporary peer-reviewed context that period length is
an established negative-Pell solvability criterion, while using a different
main construction strategy.

## ROOT Notation Choice

ROOT should keep:

```text
A_n / B_n = nth convergent
P_k, Q_k = complete-quotient state
L = full repeated-block period length, including the closing 2a0
```

This avoids collision with MathWorld's `p_n/q_n` and Unger's `P_n/q_n`.

When importing MathWorld formulas, translate:

```text
MathWorld p_n -> ROOT A_n
MathWorld q_n -> ROOT B_n
MathWorld P_n, Q_n -> ROOT P_n, Q_n
```

When importing Unger's endpoint theorem, translate:

```text
Unger m -> ROOT L
Unger P_(m-1) -> ROOT A_(L-1)
Unger q_(m-1) -> ROOT B_(L-1)
```

## What Can Be Promoted

ROOT can promote the following to theorem-support notes once a proof appendix
is written in ROOT notation:

| Fact | Source support | Promotion status |
|---|---|---|
| Square-root continued fractions are periodic | Ikenaga, Unger/Olds trail | source-backed theorem statement |
| Convergent norm identity with `Q_(n+1)` | MathWorld, Unger PQa trail | needs ROOT-notation appendix |
| Odd period gives a negative Pell seed | Ikenaga, Unger | ready for appendix treatment |
| Even period blocks the negative branch | Ikenaga, MathWorld translation, ROOT-62 route | needs reverse-direction appendix |
| Period indexing convention | MathWorld compared to Ikenaga | must be stated in every theorem draft |

## What Still Must Not Be Promoted

ROOT should not yet say the negative Pell theorem is public-ready. The source
custody is improved, but publication still needs:

1. a self-contained notation section;
2. a cited or derived complete-quotient norm identity;
3. a cited or derived period-return condition;
4. a reverse-direction argument in the same notation;
5. a role review that checks every imported theorem statement.

## Next Slice

The next paper should be:

```text
ROOT-64: Complete-Quotient Theorem Appendix
```

It should not add examples. It should write the complete-quotient machinery in
ROOT notation and decide whether ROOT-62 can be upgraded from structural
assembly to publication-ready theorem support.

## Boundary

This packet is source custody. It adds no symbolic, mystical, biological,
medical, fertility, pregnancy, embryology, or developmental claim.
