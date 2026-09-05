# Negative Pell Publication Package

Status: Markdown publication package ready; rendered artifact pending
Owner packet: ROOT-71

## Package

ROOT-71 packages the proof-complete negative Pell period-parity theorem as a
reader-facing Markdown source document.

Current label:

```text
Markdown publication package ready; rendered artifact pending
```

## Theorem

For positive nonsquare integer `D`, with:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

in ROOT's full-block convention:

```text
x^2 - D y^2 = -1 has integer solutions iff L is odd.
```

## Attribution

Primary checked external support:

- Mollin/Srinivasan, "Pell Equations: Non-Principal Lagrange Criteria and
  Central Norms," Canadian Mathematical Bulletin 55(4), 2012, 774-782.

Supporting checks:

- Bosma/Kraaikamp, "Continued Fractions."
- MathWorld, "Pell Equation."
- Ikenaga, "The Fermat-Pell Equation."

Unchecked cross-check targets:

- Mollin, "Fundamental Number Theory with Applications," second edition,
  Corollary 5.7, page 236.
- Olds, "Continued Fractions."

## Validation Decision

`git diff --check` is sufficient for the Markdown source package.

PROOF validation should be reconsidered only when ROOT creates a rendered
artifact such as a PDF, site page, or publication bundle.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
