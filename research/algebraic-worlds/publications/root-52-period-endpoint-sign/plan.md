# ROOT-52 Plan: Period Endpoint Sign

Status: draft-started
Claim stage: proof-appendix scaffold

## Key Question

What norm sign appears at the convergent ending one period of the continued
fraction for `sqrt(D)`?

## Working Claim

If:

```text
sqrt(D) = [a0; overline(a1, ..., aL)]
```

and `p_{L-1}/q_{L-1}` is the convergent ending the first period, then:

```text
p_{L-1}^2 - D q_{L-1}^2 = (-1)^L
```

This gives the odd-period direction of negative Pell: when `L` is odd, the
endpoint convergent is a norm `-1` seed.

Indexing note: `p_{L-1}/q_{L-1}` uses partial quotients through `a_{L-1}`.
The period block itself is `a1, ..., aL`, with `aL = 2a0` in the standard
square-root expansion.

## Method

1. State the endpoint-sign formula.
2. Verify it against ROOT-49's sample rows.
3. Explain why odd `L` produces a negative Pell seed.
4. Keep the even-period nonexistence direction source-gated.
5. Preserve indexing discipline.

## Deliverable

A draft appendix scaffold, findings file, source ledger, role review, figure
plan, and SVG showing one-period endpoint sign.

## Role Gates

- Mathematical Custodian: verify formula, indexing, and sample rows.
- Source Steward: keep the full iff theorem gated.
- Visual Editor: show endpoint-to-norm sign route.
- Boundary Keeper: prevent parity from becoming numerological symbolism.

## Cross-Paper Interfaces

- Extends ROOT-51's convergent norm identity.
- Supports ROOT-48's period-parity theorem scaffold.
- Explains ROOT-49's odd-period witness rows.
