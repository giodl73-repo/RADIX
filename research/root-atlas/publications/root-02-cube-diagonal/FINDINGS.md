# ROOT-02 Findings

## From: initial source sweep, 2026-08-30

F-01. The mathematical core is secure: the unit-cube space diagonal has length
`sqrt(3)` by either two Pythagorean applications or the modern
three-dimensional distance formula.

F-02. ROOT-02 should explicitly reuse ROOT-01: the base diagonal is `sqrt(2)`,
and the cube diagonal is the hypotenuse of a right triangle with legs
`sqrt(2)` and `1`.

F-03. The coordinate proof gives a compact second route:
`sqrt((1 - 0)^2 + (1 - 0)^2 + (1 - 0)^2) = sqrt(3)`.

F-04. The main communication risk is diagrammatic: a 3D projection can make the
right triangle look distorted. Figure labels must name the actual 3D segments.

F-05. The phrase "from square to cube" is interpretive framing. The theorem is
the length claim; the dimensional transition is the essay's reading.

## Blocking Items

- B-01. Resolved for draft stage: use both constructive and coordinate
  derivations.
- B-02. Resolved for draft stage: create a figure that labels base diagonal,
  vertical edge, and space diagonal.

## Ready To Draft

ROOT-02 can be a shorter paper than ROOT-01 because it depends on the
Pythagorean and exact-versus-approximation discipline already established.
