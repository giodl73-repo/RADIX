# ROOT-28 Plan: Gaussian Euclidean Division

Status: draft-started
Claim stage: internal lemma proof

## Key Question

Can ROOT prove one real Gaussian-integer lemma instead of only pointing toward
the two-square theorem?

## Working Claim

The Gaussian integers admit Euclidean division by the norm:

```text
for alpha, beta in Z[i], beta != 0
there exist q, r in Z[i] such that
alpha = q beta + r
and N(r) < N(beta)
```

## Method

1. Divide in the complex plane: `z = alpha / beta`.
2. Choose a Gaussian integer `q = m + ni` nearest to `z`.
3. Set `r = alpha - q beta`.
4. Use the nearest-integer bounds on the real and imaginary coordinates.
5. Conclude `N(r) < N(beta)`.

## Deliverable

A proof draft, findings file, source ledger, role review, figure plan, and one
SVG showing the nearest-lattice-point square.

## Role Gates

- Mathematical Custodian: verify the norm inequality is strict.
- Source Steward: mark downstream UFD/Fermat consequences as not proved here.
- Visual Editor: show rounding geometry without decorative symbolism.
- Boundary Keeper: no metaphysical reading of lattice position.

## Cross-Paper Interfaces

- Fulfills the first major proof debt named in ROOT-27.
- Supports a later proof that `Z[i]` is a Euclidean domain.
- Does not by itself prove Fermat's two-square theorem.
