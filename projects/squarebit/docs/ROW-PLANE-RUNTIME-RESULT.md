# Row/Plane Runtime Bakeoff Result

Status: **measured, reproduced, null for adaptive switching**

The final release pair shares benchmark identity
`c02b42ecdc535b7d37dacdc16260d2f24e8125163274144466acb9e0c2743f68`.
Reports are retained under
`target/research/row-plane-runtime/accepted-pass-{1,2}.txt`.

## Result

The pre-outcome selected policy does not satisfy the bright-spot rule at sparse,
medium, or dense population levels.

Every density reproduced the same gate values:

- selected is nondominated on the row-lifecycle owner fixture;
- selected is nondominated on the plane-eligibility owner fixture;
- selected has **no** strict phase-shift win at lengths 16, 64, 256, or 1024;
- selected does not lose to eager dual in every phase-shift fixture;
- alternating access remains an explicit loss or tie.

The missing condition is decisive: selection never strictly dominates both
fixed layouts in even one phase-shift length, versus the preregistered
requirement of at least two.

## Interpretation

The experiment confirms the underlying orientation specialization: packed rows
remain appropriate for item-local work and bitplanes for population-wide work.
It does not show that dynamically converting between them is better than
choosing a fixed conventional owner for the measured workload.

This is therefore:

- a **null result** for adaptive row/plane switching;
- conventional representation evidence, not Squarebit-specific evidence;
- a reason to stop selector investment unless a materially different workload
  or physical two-axis access mechanism removes conversion cost.

Eager dual also remains a conventional control rather than a universal winner:
the selector was not worse than eager dual in every phase-shift fixture, but
that was insufficient to create a strict fixed-layout advantage.

## Protocol repairs

The first reproduction attempts exposed small-kernel calibration variance.
Accepted calibration now targets 40 ms while admission requires a retained
20 ms median. Minimum remains reported as variance evidence.

## Classification

**Null.** The strongest current conditional Squarebit bright-spot candidate did
not survive measured conversion-aware comparison.
