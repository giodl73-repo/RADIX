# ROOT-79 Findings

Status: source hardening complete

## Findings

F-01. The constructible-number source chain is stable enough for private
publication-facing use.

F-02. The square-root construction claim is supported by independent references
that prove constructible numbers are closed under square roots.

F-03. The coordinate-intersection argument is source-backed: line-line
intersections are linear, while line-circle and circle-circle intersections
reduce to quadratic equations.

F-04. The quadratic tower and degree obstruction are independently checked.

F-05. `cuberoot(2)` remains the cleanest first impossibility boundary because
`x^3 - 2` is irreducible over `Q` and has degree `3`.

## Decisions

- Mark the constructible-root ladder as source-hardened for private
  publication-facing use.
- Keep final public release gated by proof-polish, citation style, licensing,
  and portfolio visibility approval.
- Keep constructibility separate from integer-rectangle visibility.
