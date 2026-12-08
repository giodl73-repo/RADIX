# ROOT-31 Plan: Modular Square Root of Minus One

Status: draft-started
Claim stage: conditional lemma proof

## Key Question

How does ROOT get the modular input needed for Fermat's two-square theorem?

## Working Claim

For an odd prime `p` with:

```text
p == 1 mod 4
```

Wilson's theorem gives a square root of `-1` modulo `p`:

```text
x^2 == -1 mod p
```

with:

```text
x = ((p - 1) / 2)!
```

## Method

1. State Wilson's theorem as a source/proof dependency.
2. Split `(p - 1)!` into lower and upper halves.
3. Pair upper-half terms with negatives of lower-half terms.
4. Use `p == 1 mod 4` to make the sign positive.
5. Conclude `((p - 1) / 2)!^2 == -1 mod p`.

## Deliverable

A lemma draft, findings file, source ledger, figure plan, role review, and one
SVG showing the half-factorial pairing.

## Role Gates

- Mathematical Custodian: verify the sign count.
- Source Steward: keep Wilson's theorem as source debt unless proved later.
- Visual Editor: make the pairing readable.
- Boundary Keeper: no symbolic reading of congruence classes.

## Cross-Paper Interfaces

- Supplies the modular bridge left open by ROOT-30.
- Enables a later ROOT-32 assembly of Fermat's two-square theorem.
- Does not itself prove the full two-square theorem.
