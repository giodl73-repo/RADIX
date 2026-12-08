# Complete-Quotient Source Custody

Status: active source-custody note
Owner packet: ROOT-63

## Purpose

This note records the source-custody outcome for the complete-quotient facts
behind ROOT's negative Pell theorem assembly.

## Source Outcome

| Need | Current support | Publication posture |
|---|---|---|
| Recurrences for `P_n`, `Q_n`, and `a_n` | MathWorld | usable formula cross-check |
| Convergent norm identity with `Q_(n+1)` | MathWorld and Unger proof trail | needs ROOT-notation appendix |
| Full-block period form for `sqrt(D)` | Ikenaga and Unger | usable theorem statement |
| Negative Pell period parity | Ikenaga; MathWorld after index translation; Chiang et al. as context | theorem statement supported, proof appendix still required |
| Period-return indexing | MathWorld compared to Ikenaga/Unger | must be explicitly translated |

## Decision

ROOT-63 does not by itself promote ROOT-62 to publication-ready status. It
does, however, reduce the remaining work to one clear next slice:

```text
ROOT-64: Complete-Quotient Theorem Appendix
```

That appendix should write the complete-quotient norm identity, period-return
condition, and reverse-direction argument in ROOT notation, with citations
attached to each imported theorem fact.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
