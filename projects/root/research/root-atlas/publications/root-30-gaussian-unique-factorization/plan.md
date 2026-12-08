# ROOT-30 Plan: Gaussian Unique Factorization

Status: draft-started
Claim stage: internal theorem proof

## Key Question

Can ROOT close the Euclidean-domain-to-UFD proof debt for Gaussian integers?

## Working Claim

Using ROOT-28 and ROOT-29, ROOT can prove that every nonzero nonunit Gaussian
integer factors into irreducibles, and that the factorization is unique up to
order and multiplication by units.

## Method

1. Use norm descent to prove factorization existence.
2. Use Bezout from ROOT-29 to prove Euclid's lemma.
3. Use Euclid's lemma to compare two irreducible factorizations.
4. Track associates by the four Gaussian units:
   `1`, `-1`, `i`, and `-i`.
5. Keep Fermat's two-square theorem unpromoted until the modular lemma is
   added.

## Deliverable

A proof draft, findings file, source ledger, role review, figure plan, and one
SVG showing the existence and uniqueness proof paths.

## Role Gates

- Mathematical Custodian: verify existence and uniqueness proof structure.
- Source Steward: keep the modular lemma and Fermat theorem as downstream debt.
- Visual Editor: make the two proof paths legible.
- Boundary Keeper: no symbolic reading of factorization.

## Cross-Paper Interfaces

- Depends on ROOT-28 for Euclidean division.
- Depends on ROOT-29 for gcds and Bezout.
- Supplies the UFD step named in ROOT-27.
- Leaves `sqrt(-1) mod p` for a later number-theory packet.
