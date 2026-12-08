# ROOT-29 Plan: Gaussian GCD and Bezout

Status: draft-started
Claim stage: internal lemma proof

## Key Question

What does ROOT get immediately from Euclidean division in `Z[i]`?

## Working Claim

Euclidean division from ROOT-28 gives a terminating Euclidean algorithm in the
Gaussian integers. The last nonzero remainder is a greatest common divisor,
and back-substitution gives a Bezout identity:

```text
g = x alpha + y beta
```

for Gaussian integers `x` and `y`.

## Method

1. Start with `alpha` and `beta`, with `beta != 0`.
2. Divide repeatedly using ROOT-28:
   `alpha_k = q_k alpha_{k+1} + alpha_{k+2}`.
3. Track that `N(alpha_{k+2}) < N(alpha_{k+1})`.
4. Use descent in nonnegative integers to show termination.
5. Prove the last nonzero remainder divides the previous remainders backward.
6. Back-substitute to express the gcd as a linear combination.

## Deliverable

A proof draft, findings file, source ledger, figure plan, role review, and one
SVG showing the norm-descent chain and back-substitution loop.

## Role Gates

- Mathematical Custodian: verify divisibility and Bezout claims.
- Source Steward: keep UFD and Fermat theorem as downstream proof debt.
- Visual Editor: keep algorithm flow legible.
- Boundary Keeper: no symbolic reading of descent or gcd.

## Cross-Paper Interfaces

- Depends on ROOT-28.
- Supports a later Euclidean-domain-to-UFD packet.
- Does not prove Fermat's two-square theorem.
