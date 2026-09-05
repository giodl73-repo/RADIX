# ROOT-84 Sources

Status: source hardening ledger

## Checked Sources

| Source | Use | Status |
|---|---|---|
| Bruce Ikenaga, Millersville University, `Periodic Continued Fractions` | Lagrange theorem statement, quadratic irrational standard form, algorithm, finite-state proof structure, and repeated-state conclusion. | checked |
| Gautam G. Krishnan, Cornell University, `Continued Fractions` | Definitions of periodic continued fractions, periodic-to-quadratic direction, and theorem statement that quadratic surds have periodic continued fractions. | checked |
| Amrik Singh Nimbran and Paul Levrie, `Patterns in Continued Fractions of Square Roots`, Journal of Integer Sequences 26 (2023) | Contemporary square-root continued-fraction context, standard periodic form for `sqrt(d)`, and bibliography for textbook sources. | checked |

## URLs

- https://sites.millersville.edu/bikenaga/number-theory/periodic-continued-fractions/periodic-continued-fractions.html
- https://pi.math.cornell.edu/~gautam/ContinuedFractions.pdf
- https://cs.uwaterloo.ca/journals/JIS/VOL26/Nimbran/nimbran14.pdf

## Source Map

| ROOT claim | Source support |
|---|---|
| Periodic continued fractions correspond to quadratic irrationals in Lagrange's theorem. | Ikenaga theorem statements; Cornell Theorems 5.2 and 5.3; Nimbran/Levrie historical statement. |
| A quadratic irrational can be written in `(m + sqrt(d))/s` form with a divisibility condition. | Ikenaga standard-form lemma and algorithm setup. |
| The complete-quotient algorithm preserves the same radical term and integer state data. | Ikenaga algorithm; ROOT-69 internal recurrence. |
| Finite state repetition proves periodicity. | Ikenaga proof steps showing finitely many state values and repeated pairs. |
| Nonsquare integer square roots have periodic continued fractions. | Cornell quadratic-surd theorem statement; Nimbran/Levrie standard `sqrt(d)` period form. |
| ROOT-83's proof remains a forward square-root theorem, not the full Lagrange `iff`. | ROOT-83 boundary plus source map distinction between forward and reverse directions. |

## Source Decision

ROOT-84 closes the main source-custody gap for the private square-root
periodicity proof packet. ROOT can now label the packet:

```text
private proof-complete; source-hardened; final public release still gated
```

Remaining public-release gates:

- proof-polish review of ROOT's exposition and notation;
- final citation formatting;
- rights/licensing review for any quoted or adapted material;
- portfolio approval before visibility or publication.
