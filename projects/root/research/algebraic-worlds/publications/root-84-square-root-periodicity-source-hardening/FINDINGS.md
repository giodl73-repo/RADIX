# ROOT-84 Findings

Status: source hardening complete

## Findings

F-01. ROOT-83's finite-state proof aligns with the standard Lagrange-theorem
proof idea.

F-02. Ikenaga is the best fit for ROOT's state-machine exposition because it
uses integer state data and repeated pairs.

F-03. Cornell supplies a compact course-note statement of the periodic
continued-fraction theorem for quadratic surds.

F-04. Nimbran and Levrie supply contemporary square-root period context and
the standard `sqrt(d)` repeated-block form.

F-05. The full Lagrange `iff` theorem should remain separate from ROOT-83's
limited forward square-root proof until ROOT writes or sources the reverse
direction in ROOT notation.

## Decision

Mark ROOT-83 as source-hardened for private publication-facing use. Keep final
public release gated by proof-polish, citation formatting, rights/licensing,
and portfolio visibility approval.
