# Best-Approximation Proof Completion

Status: private, internally proof-complete
Owner: ROOT-86 / pulse 103

## Decision

ROOT now has a self-contained proof that each continued-fraction convergent
`p_n/q_n` (`n>=1`) uniquely minimizes `|q alpha-p|` among integer pairs with
`0<q<q_(n+1)`. This is a *second-kind* approximation theorem. The separate
ordinary-distance objective `|alpha-p/q|` is not claimed under the same
threshold; `sqrt(6)` supplies an exact counterexample to that overstatement.

## Custody

The theorem, full case split, examples, sources, simulated role review, and
two independent traces are in
`research/algebraic-worlds/publications/root-86-best-approximation-proof/`
and `signals/simulate/`.

This completes the best-approximation item in the continued-fractions backlog
at private proof status. Public publication remains gated by external proof
review, final citations, rights/licensing, and portfolio visibility approval.
