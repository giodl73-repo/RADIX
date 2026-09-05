# Square-Root Periodicity Source Hardening

Status: source-hardened for private publication-facing use
Owner packet: ROOT-84

## Result

ROOT-84 attaches stable source custody to ROOT-83:

```text
D positive nonsquare integer -> sqrt(D) has an eventually periodic continued
fraction.
```

## Source-Backed Claims

| Claim | Status |
|---|---|
| Periodic continued fractions correspond to quadratic irrationals in Lagrange's theorem. | checked |
| Quadratic irrational algorithms can be tracked by integer state data. | checked |
| Finite state repetition proves periodicity. | checked |
| Nonsquare integer square roots have periodic continued fractions. | checked |
| ROOT-83 remains a forward square-root theorem, not the full `iff` theorem. | checked |

## Checked Sources

- Bruce Ikenaga, Millersville University, `Periodic Continued Fractions`.
- Gautam G. Krishnan, Cornell University, `Continued Fractions`.
- Amrik Singh Nimbran and Paul Levrie, `Patterns in Continued Fractions of
  Square Roots`, Journal of Integer Sequences 26 (2023).

## Posture

ROOT-83 and ROOT-84 together are now:

```text
private proof-complete; source-hardened; final public release still gated
```

Final public release still requires proof-polish review, citation formatting,
rights/licensing review, and portfolio visibility approval.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
