# Constructible Root Source Hardening

Status: source-hardened for private publication-facing use
Owner: ROOT-79

## Decision

ROOT-79 source-hardens the ROOT-78 constructible-root proof ladder.

The hardened claim is:

```text
Straightedge-compass construction is algebraically quadratic.
Square roots fit that engine; cuberoot(2) does not.
```

This does not make ROOT-78 public. It means the private theorem packet now has
stable references for the standard constructible-number facts it uses.

## Hardened Layers

| Layer | ROOT use | Source outcome |
|---|---|---|
| Construction rules | Points, lines, circles, and intersections are the legal operations. | checked in Utah and Kaplan notes |
| Field closure | Constructible real/complex numbers support arithmetic operations. | checked in Utah and Kaplan notes |
| Square-root closure | Positive constructible lengths have constructible square roots. | checked in Utah and Kaplan notes |
| Intersection algebra | Line-line is linear; line-circle and circle-circle reduce to quadratic equations. | checked in Utah, Scott, and Kaplan notes |
| Tower gate | Each new nontrivial coordinate can be placed in a quadratic extension. | checked in Utah and Kaplan notes |
| Degree obstruction | Constructible algebraic numbers have degree dividing a power of `2`. | checked in Utah and Kaplan notes |
| Cube duplication | `cuberoot(2)` has degree `3`, so it is not constructible. | checked in Utah; ROOT retains the rational-root irreducibility proof |

## Main Source Fit

The Utah constructible-number notes align most directly with ROOT-78:

- they define the straightedge-compass game from marked points `0` and `1`;
- they prove constructible numbers form a field;
- they prove square-root closure;
- they analyze line-line, line-circle, and circle-circle intersections through
  field algebra;
- they conclude that constructible numbers have algebraic degree dividing a
  power of `2`;
- they state the `cuberoot(2)` obstruction as a corollary.

## Independent Cross-Checks

The University of Toronto notes give a compact coordinate proof that:

- lines and circles drawn over a field `F` have equations with coefficients in
  `F`;
- line-line intersections remain in `F`;
- line-circle and circle-circle intersections generate degree `1` or `2`
  extensions.

Kaplan's Harvard/UPenn notes independently check the same spine:

- construction rules;
- constructible real numbers and coordinate equivalence;
- square-root closure;
- intersection fields;
- quadratic-extension chains;
- the degree gate.

## Updated ROOT-78 Posture

Before ROOT-79:

```text
private proof-complete; source hardening needed
```

After ROOT-79:

```text
private proof-complete; source-hardened; final public release still gated
```

The next useful move is a private rendered constructible-root boundary sheet
that shows:

```text
sqrt(n): allowed by quadratic construction
cuberoot(2): blocked by degree 3
```

## Boundary

This source-hardening pass adds no symbolic, mystical, biological, medical,
fertility, pregnancy, embryology, or developmental claim.
