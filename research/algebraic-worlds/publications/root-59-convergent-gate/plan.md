# ROOT-59 Plan: Convergent Gate

Status: draft-started
Claim stage: proof note

## Key Question

Can ROOT prove that every positive negative Pell solution appears as a
continued-fraction convergent of `sqrt(D)`?

## Working Claim

Yes. The negative Pell norm equation gives an approximation sharper than
Legendre's `1/(2q^2)` threshold, and Legendre's theorem then forces the
fraction to be a convergent.

## Method

1. Prove `gcd(x, y) = 1` from `x^2 - D y^2 = -1`.
2. Derive the approximation identity from norm factorization.
3. Prove the denominator is larger than `2y^2`.
4. Apply Legendre's theorem.
5. Preserve the endpoint-placement gate as open.

## Deliverable

A proof note, draft, findings file, sources file, figure plan, role review, and
SVG diagram closing the convergent gate.

## Role Gates

- Mathematical Custodian: check the inequality and edge case.
- Source Steward: verify Legendre theorem support.
- Boundary Keeper: prevent convergent status from becoming endpoint status.
- Visual Editor: show the closed gate and remaining endpoint gate.

## Cross-Paper Interfaces

- Closes one gate named in ROOT-58.
- Uses approximation pressure from the negative Pell norm equation.
- Leaves the endpoint-placement gate for a later packet.
