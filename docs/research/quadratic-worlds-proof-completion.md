# Quadratic worlds proof completion

ROOT-87 consolidates the ROOT-37 quadratic-field draft and ROOT-46
real-quadratic-unit draft into one private, reader-facing proof packet. It
derives conjugation, multiplicative norm, and inverse in `Q(sqrt(d))`; then
switches explicitly to the visible order `Z[sqrt(D)]` for Pell-style integer
solutions. A norm-one unit acts by an integer matrix of determinant one and
therefore bijects every fixed-norm solution set.

The distinction matters at `D=5`: `(1+sqrt(5))/2` is an algebraic integer
outside the visible order. This packet does not classify maximal orders,
fundamental units, or all generalized Pell solutions. It connects three
exact rows to ROOT-85 without using convergent examples as theorem premises.

Evidence: [ROOT-87 packet](../../research/algebraic-worlds/publications/root-87-quadratic-worlds-proof/draft.md),
[source ledger](../../research/algebraic-worlds/publications/root-87-quadratic-worlds-proof/sources.md),
[argument trace](../../signals/simulate/argument/root-87-quadratic-worlds-argument-2026-09-19.md),
[derivation trace](../../signals/simulate/derivation/root-87-quadratic-worlds-derivation-2026-09-19.md),
and exact checker `scripts/check-quadratic-worlds-cases.py`.

The result is private proof-complete, not cleared for publication or a
TRACKER pointer update.

For the later full-ring and matrix interfaces, use the private
[ROOT-87/88/89 reader map](../../research/algebraic-worlds/publications/root-90-quadratic-sequence-hardening/coherence-sheet.md).
