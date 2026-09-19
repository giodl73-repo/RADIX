# Full-basis unit action proof completion

ROOT-89 extends ROOT-87's visible-order norm-one matrix to the full
quadratic integer basis supplied by ROOT-88 for `d=1 mod 4`. With
`omega=(1+sqrt(d))/2` and `k=(1-d)/4`, multiplication by `r+s omega` has
integer matrix `[[r,-ks],[s,r+s]]` and determinant equal to its norm.
Norm-one units preserve each fixed-norm integer set; norm-minus-one units
swap the `M` and `-M` sets. The `d=5` example connects phi to both signs,
while `d=-3` shows a finite cycle rather than an unbounded ladder.

Evidence: [ROOT-89 draft](../../research/algebraic-worlds/publications/root-89-full-basis-unit-action/draft.md),
[source ledger](../../research/algebraic-worlds/publications/root-89-full-basis-unit-action/sources.md),
[argument trace](../../signals/simulate/argument/root-89-full-basis-unit-action-argument-2026-09-19.md),
[derivation trace](../../signals/simulate/derivation/root-89-full-basis-unit-action-derivation-2026-09-19.md),
and exact checker `scripts/check-full-basis-unit-action.py`.

This is private proof completion, not approval for external release or a
TRACKER pointer update.

The private [three-layer reader map](../../research/algebraic-worlds/publications/root-90-quadratic-sequence-hardening/coherence-sheet.md)
keeps the full-basis action separate from the earlier visible-order matrix.
