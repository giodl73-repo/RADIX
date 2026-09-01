# ROOT-27 Plan: Gaussian Integer Proof Roadmap

Status: draft-started
Claim stage: proof roadmap, not completed proof

## Key Question

What proof machinery would ROOT need before it can upgrade Fermat's
two-square theorem from cited classification to proved internal theorem?

## Working Claim

The natural proof route is the Gaussian integers:

```text
Z[i] = {a + bi : a, b in Z}
N(a + bi) = a^2 + b^2
```

The norm turns rectangle-diagonal arithmetic into multiplication geometry.

## Method

1. State the norm identity.
2. Explain why a representation `p = a^2 + b^2` is the same as finding a
   Gaussian integer with norm `p`.
3. Separate the easy obstruction from the hard converse.
4. List the missing lemmas needed for the converse.
5. Keep ROOT-23 labeled as classification until those lemmas are written or
   cited.

## Deliverable

A proof-roadmap draft, findings file, source ledger, role review, figure plan,
and one Gaussian lattice/norm diagram.

## Proof Ladder

```text
integer rectangle diagonal
-> sum of two squares
-> Gaussian integer norm
-> factorization behavior in Z[i]
-> p == 1 mod 4 gives a nontrivial square root of -1 mod p
-> p factors in Z[i]
-> p = a^2 + b^2
```

## Role Gates

- Mathematical Custodian: do not let the roadmap masquerade as a proof.
- Source Steward: require references for Euclidean domain or UFD behavior in
  `Z[i]`.
- Visual Editor: make the norm picture concrete.
- Boundary Keeper: no symbolic reading of real and imaginary axes.

## Cross-Paper Interfaces

- Supplies the proof route promised by ROOT-23.
- Explains why ROOT-25's rectangle rows are norm examples.
- Leaves ROOT-24 and ROOT-26 intact as construction routes, not theorem proofs.
