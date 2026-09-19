# Q(sqrt(5)) norm-orbit proof completion

ROOT-93 turns ROOT-92's complete full-ring unit group into an exact
orbit classification for every equation `N(a+b phi)=M` in `Z[phi]`.
For nonzero `M`, every orbit under the norm-one units has exactly one
positive representative in `[|M|,|M|phi²)`. A conjugate bound forces
`|b|<2|M|`, after which a finite perfect-square/parity/interval test
finds all representatives and decides whether the norm equation is empty.

Evidence: [private theorem draft](../../research/algebraic-worlds/publications/root-93-q5-norm-orbits/draft.md),
[source custody](../../research/algebraic-worlds/publications/root-93-q5-norm-orbits/sources.md),
[argument trace](../../signals/simulate/argument/root-93-q5-norm-orbits-argument-2026-09-19.md),
[derivation trace](../../signals/simulate/derivation/root-93-q5-norm-orbits-derivation-2026-09-19.md),
and `scripts/check-q5-norm-orbits.py`.

The zero-norm set is `{0}`. Norm `2` has no solution; norm `11` has two
orbits, so neither universal existence nor single-orbit transitivity is
asserted. This is specific to the full `Z[phi]` ring and private
internal proof status; external circulation and a TRACKER pointer update
remain unapproved.

The later [ROOT-94 crosswalk](q5-visible-full-orbit-crosswalk.md) shows
how these full-ring orbits subdivide when viewed in `Z[sqrt(5)]`.
