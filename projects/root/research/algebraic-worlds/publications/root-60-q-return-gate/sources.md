# ROOT-60 Sources

Status: source-gated proof-route note

## Sources Carried Forward

1. Jose Liberati, Tommaso Ferragut, Giacomo Micheli, and Joao Pedro P. Veiga,
   "Pell equation: A generalization of continued fraction and Chakravala
   algorithms using the LLL-algorithm," arXiv:2308.02742v3.
   - URL: https://arxiv.org/html/2308.02742v3
   - Supports: complete-quotient notation and the convergent norm identity
     used in ROOT-60.
   - Use boundary: formula support; final publication still needs a standard
     continued-fraction source.

2. ROOT-59 Legendre proof note.
   - Supports: any positive negative Pell solution is a continued-fraction
     convergent.
   - Use boundary: closes the convergent gate only.

3. Bruce Ikenaga, "The Fermat-Pell Equation."
   - URL: https://sites.millersville.edu/bikenaga/number-theory/fermat-pell-equation/fermat-pell-equation.html
   - Supports: theorem orientation that period parity controls negative Pell.
   - Use boundary: does not replace the local Q-return proof.

## Source Target

ROOT now needs a source or internal proof for:

```text
Q_k = 1 -> L divides k
```

for square-root complete quotients under ROOT's period convention.

Candidate source classes:

- standard continued-fraction textbooks;
- author-hosted Pell equation lecture notes with complete-quotient state
  proofs;
- a ROOT-authored complete-quotient cycle proof.
