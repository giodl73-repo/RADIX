# Constructible Root Source Hardening

Status: source-hardened for private publication-facing use
Owner packet: ROOT-79

## Result

ROOT-79 attaches stable source custody to the ROOT-78 proof ladder:

```text
square roots fit straightedge-compass construction;
cuberoot(2) is exact but not straightedge-compass constructible.
```

## Source-Backed Claims

| Claim | Status |
|---|---|
| Constructible numbers form a field. | checked |
| Positive square roots of constructible lengths are constructible. | checked |
| Line-line intersections use linear algebra over the current field. | checked |
| Line-circle and circle-circle intersections reduce to quadratic equations. | checked |
| Constructible algebraic numbers live in quadratic-extension towers. | checked |
| Constructible algebraic degrees divide powers of `2`. | checked |
| `cuberoot(2)` is not constructible because its degree is `3`. | checked |

## Checked Sources

- University of Utah, `3.2 Constructible Numbers`.
- Geoffrey Scott, University of Toronto, `Oct. 28: Impossible Constructions`.
- Nathan Kaplan, Harvard/UPenn lecture notes, `Ruler and Compass Constructions`.

## Posture

ROOT-78 and ROOT-79 together are now:

```text
private proof-complete; source-hardened; final public release still gated
```

Final public release still requires proof-polish review, citation formatting,
rights/licensing review, and portfolio visibility approval.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
