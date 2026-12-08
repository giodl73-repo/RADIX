# WP-SQ-075: guarded-flip atomicity specification

## Objective

Freeze a bounded comparison of conditional target-bit inversion against the
strongest ordinary packed atomic controls under stable and changing guards.

## FACES record

- **Frame:** guarded exchange already ties exact packed CAS. Guarded flip is
  different only because its desired target depends on the coherently observed
  prior target state.
- **Audit:** `AtomicSquarebit` already implements guarded flips with packed
  CAS, retry accounting, memory-order validation, and basic contention tests.
  It lacks matched model aliases, deterministic guard-changing histories, a
  linearizability checker, and an explicit ideal boundary.
- **Compare:** ordinary packed CAS is the owner; fetch-XOR is valid only for an
  immutable known-matching guard; a lock supplies blocking equivalence; split
  atomics are a negative control.
- **Evaluate:** concurrency, architecture, method, numeracy, reliability,
  semantics, and integrity lenses require coherent failure observations,
  deterministic schedules, retry distributions, ABA limits, and no native
  hardware inference.
- **Slice:** four states, two axes, two guard values, six bounded history
  families, four conventional models, one symbolic ideal lower bound, and one
  canonical result report.

## Deletion target

Delete the intuition that guarded flip is a hardware bright spot merely
because a fixed expected/desired CAS pair cannot express it. Either retain a
bounded semantic or ideal-architecture distinction, or classify it as another
packed null.

## Exit gate

- packed and wrapper aliases are exact;
- guard-changing histories are linearizable and deterministic;
- fetch-XOR is confined to its valid stable-guard fixture;
- retries and coherent failure observations remain visible;
- no unresolved critical or major finding.
