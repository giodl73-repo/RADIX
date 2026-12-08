# ROOT-61 Sources

Status: conditional proof note with source gate

## Sources Carried Forward

1. Jose Liberati, Tommaso Ferragut, Giacomo Micheli, and Joao Pedro P. Veiga,
   "Pell equation: A generalization of continued fraction and Chakravala
   algorithms using the LLL-algorithm," arXiv:2308.02742v3.
   - URL: https://arxiv.org/html/2308.02742v3
   - Supports: complete-quotient notation and norm identity used by the
     negative Pell proof chain.
   - Use boundary: source support for formulas, not final textbook custody.

2. MathWorld, "Pell Equation."
   - URL: https://mathworld.wolfram.com/PellEquation.html
   - Supports: formula cross-checking for complete quotients, convergents, and
     Pell identities.
   - Use boundary: period-indexing conventions must be translated.

3. ROOT-59 and ROOT-60 internal proof notes.
   - Supports: convergent gate and Q-return reduction.
   - Use boundary: depend on complete-quotient facts that still need final
     source custody.

## Source Gate

ROOT-61 uses the standard square-root reduced-state invariant:

```text
0 < sqrt(D) - P_k < Q_k.
```

Final publication should cite or prove this invariant from a standard
continued-fraction treatment of quadratic surds.

## Source Targets

- Stark, `An Introduction to Number Theory`, Theorem 7.26, if obtained.
- A standard continued-fraction textbook proving square-root complete quotient
  bounds and return-state structure.
- A ROOT-authored complete-quotient invariant appendix.
