# ROOT-42: Periodic Continued Fraction Scaffold

Status: draft-started
Claim stage: theorem-scaffold draft, not publication-ready

## 1. Why a Scaffold Is Needed

ROOT now has several continued-fraction examples:

```text
sqrt(2) = [1; overline(2)]
sqrt(3) = [1; overline(1, 2)]
sqrt(5) = [2; overline(4)]
```

ROOT-38 derived `sqrt(2)`. ROOT-40 compared three square roots. ROOT-41 derived
the `sqrt(3)` and `sqrt(5)` remainder cycles.

The examples are strong, but examples are not the theorem. ROOT-42 records the
theorem target and the proof obligations.

## 2. The Theorem Target

The standard theorem is:

```text
A real irrational number has an eventually periodic continued fraction iff it
is a quadratic irrational.
```

This has two directions:

```text
quadratic irrational -> eventually periodic continued fraction
eventually periodic continued fraction -> quadratic irrational
```

ROOT has examples for the first direction. It does not yet have a publication
proof for either direction.

## 3. Status Map

![Periodic continued fraction scaffold](figures/periodic-continued-fraction-scaffold.svg)

| Direction | ROOT use | Current status | Publication gate |
|---|---|---|---|
| quadratic irrational -> eventually periodic | explains repeated square-root examples | scaffolded | cite or prove finite-state argument |
| eventually periodic -> quadratic irrational | future classification from pattern | source-gated | cite or prove reverse direction |

## 4. Forward Direction Proof Shape

For square roots, the continued-fraction algorithm repeatedly transforms a
remainder involving the same root. A proof must show:

- the remainder can be normalized into a controlled algebraic form;
- only finitely many normalized states are possible for a fixed quadratic
  irrational;
- the algorithm cannot terminate for an irrational;
- therefore some previous state must repeat;
- once a state repeats, the continued fraction is periodic.

This is the finite-state idea. ROOT-41 demonstrated it in two examples, but a
general proof needs a stronger normalization argument.

## 5. Reverse Direction Proof Shape

The reverse direction starts with a repeating continued fraction. A proof must
show:

- a repeating tail satisfies a fractional linear self-equation;
- clearing denominators gives a quadratic equation;
- the value is irrational unless the continued fraction actually terminates;
- therefore the number is a quadratic irrational.

This direction matters if ROOT later wants to infer algebraic type from a
periodic continued-fraction pattern.

## 6. What ROOT Has Right Now

ROOT currently has:

- derived examples for `sqrt(2)`, `sqrt(3)`, and `sqrt(5)`;
- a comparative table of periods and first terms;
- a Pell link for the `sqrt(2)` case;
- an explicit source gate for the general theorem.

This is enough for private research navigation and sample planning. It is not
enough for final publication.

## 7. Boundary

ROOT-42 does not say:

- all irrational numbers have periodic continued fractions;
- observed repetition is evidence of symbolic force;
- examples prove the theorem;
- continued fractions replace algebraic definitions.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 8. Publication Gate

Before publication, ROOT-42 needs:

- a standard source for Lagrange's theorem on continued fractions;
- a proof-expansion pass for the finite-state argument;
- a proof or citation for the reverse direction;
- verification that examples in ROOT-38 through ROOT-41 match the cited
  theorem notation.

## 9. Next Move

ROOT can now continue by:

1. writing the forward-direction proof appendix; or
2. building a Pell/norm comparison table for `D = 2`, `D = 3`, and `D = 5`; or
3. moving into complex roots from `Q(i)`.
