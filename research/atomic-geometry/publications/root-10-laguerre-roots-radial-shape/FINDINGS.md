# ROOT-10 Findings

## From: Laguerre/radial source sweep, 2026-08-30

F-01. The next depth step is not another node-count table. It is the factor
structure of hydrogen-like radial functions.

F-02. Associated Laguerre polynomials are the controlled source of finite
radial roots in the standard hydrogen-like solution.

F-03. Normalization constants and exponential decay shape amplitudes but do not
create finite positive radial nodes. The polynomial factor does that.

F-04. The count `n - l - 1` matches the degree of the node-producing polynomial
factor in the radial function.

F-05. A low example such as `2s` is enough for draft stage because it has one
radial node and does not require a table of complicated polynomials.

F-06. The paper must distinguish radial wavefunction from radial probability.
Nodes align, but maxima and interpretive plots differ.

F-07. Hydrogen-like source custody remains essential. Many-electron atoms
require approximations and do not carry the exact same Laguerre form.

## Blocking Items

- B-01. Resolved for draft stage: map radial-function factors.
- B-02. Resolved for draft stage: connect polynomial roots to radial nodes.
- B-03. Deferred: exact normalized formulas.
- B-04. Deferred: radial probability plots.

## Ready To Draft

ROOT-10 can deepen ROOT's root thesis by showing how zero locations arise from
polynomial structure inside quantum wavefunctions.
