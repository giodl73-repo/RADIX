# ROOT-42 Findings

F-01. ROOT-38 through ROOT-41 give examples of periodic continued fractions for
square roots:

```text
sqrt(2) = [1; overline(2)]
sqrt(3) = [1; overline(1, 2)]
sqrt(5) = [2; overline(4)]
```

F-02. These examples motivate, but do not prove, the general theorem:

```text
A real irrational number has an eventually periodic continued fraction iff it
is a quadratic irrational.
```

F-03. The forward-use direction for ROOT is:

```text
quadratic irrational -> eventually periodic continued fraction
```

This is the direction needed to explain why square-root examples repeat.

F-04. The reverse direction is:

```text
eventually periodic continued fraction -> quadratic irrational
```

This is needed if ROOT later wants to infer algebraic type from a continued
fraction pattern.

F-05. A proof scaffold for the square-root direction should track remainder
states exactly, show that only finitely many normalized states can appear, and
conclude that some state must repeat.

F-06. ROOT is not ready to publish the theorem until it has a standard
continued-fraction source or a full internal proof appendix.

## Boundaries

- B-01. ROOT-42 is a theorem scaffold, not a completed proof.
- B-02. ROOT-42 does not claim all irrational numbers have periodic continued
  fractions.
- B-03. ROOT-42 does not treat periodicity as symbolic or mystical evidence.
- B-04. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a clean theorem target for the continued-fraction branch. The
examples are meaningful because they sit under a known quadratic-irrational
periodicity theorem, but publication requires citation or proof.
