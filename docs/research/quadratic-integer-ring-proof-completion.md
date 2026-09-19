# Quadratic integer ring proof completion

ROOT-88 closes ROOT-87's full-integer-ring boundary. It proves that a
quadratic field with squarefree parameter `d` has full integer ring
`Z[sqrt(d)]` for `d=2,3 mod4`, and `Z[(1+sqrt(d))/2]` for `d=1 mod4`.
The proof names the monic-factor/Gauss-lemma input, derives the half-integer
coordinate restriction, then exhausts the parity cases. For `d=1 mod4`,
the earlier visible order is an additive index-two subring.

Evidence: [ROOT-88 draft](../../research/algebraic-worlds/publications/root-88-quadratic-integer-ring-proof/draft.md),
[source ledger](../../research/algebraic-worlds/publications/root-88-quadratic-integer-ring-proof/sources.md),
[argument trace](../../signals/simulate/argument/root-88-quadratic-integer-ring-argument-2026-09-19.md),
[derivation trace](../../signals/simulate/derivation/root-88-quadratic-integer-ring-derivation-2026-09-19.md),
and exact checker `scripts/check-quadratic-integer-ring-cases.py`.

This is private proof completion, not approval for external release or a
TRACKER pointer update.

The private [three-layer reader map](../../research/algebraic-worlds/publications/root-90-quadratic-sequence-hardening/coherence-sheet.md)
shows how this full ring relates to ROOT-87's visible order and ROOT-89's
unit matrix.
