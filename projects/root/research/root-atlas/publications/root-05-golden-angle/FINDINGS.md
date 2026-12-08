# ROOT-05 Findings

## From: golden-angle source sweep, 2026-08-30

F-01. The golden angle should be derived from a circle split in golden ratio,
not introduced first as `137.5` degrees.

F-02. There are two companion angles. The larger is `360 / phi`, approximately
`222.5` degrees. The smaller is `360 / phi^2`, approximately `137.5` degrees.
ROOT should explain the convention rather than hide the larger angle.

F-03. Repeated placement by a rational turn fraction eventually repeats exact
radial directions. Repeated placement by an irrational turn fraction never
exactly repeats, which is the mathematical entry point for spacing.

F-04. Fibonacci approximants explain why near-alignments appear in consecutive
families. This is an approximation claim, not a biological claim.

F-05. Phyllotaxis literature uses the golden angle seriously, but also warns
against turning it into a universal cause. ROOT-05 should hand biology to
ROOT-06.

F-06. "Optimal" is unsafe unless the paper states the objective function or
selection criterion. ROOT-05 should say "spacing pressure" or "model behavior"
unless citing a specific source.

## Blocking Items

- B-01. Resolved for draft stage: derive both golden angles.
- B-02. Resolved for draft stage: add a circle-turn figure.
- B-03. Deferred: formal Diophantine approximation source.
- B-04. Deferred: plant measurements and mechanism.

## Ready To Draft

ROOT-05 can be a math-first bridge from phi to turn fractions. It should close
with a strict handoff: phyllotaxis begins only when measurement and mechanism
enter.
