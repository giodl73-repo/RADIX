# ROOT-12 Findings

## From: configuration-exception source sweep, 2026-08-30

F-01. Chromium and copper are the right first examples because they are common
introductory exceptions and connect directly to `d` subshell occupancy.

F-02. The naive Aufbau predictions are:

```text
Cr predicted: [Ar] 4s^2 3d^4
Cu predicted: [Ar] 4s^2 3d^9
```

The commonly referenced ground configurations are:

```text
Cr reference: [Ar] 3d^5 4s^1
Cu reference: [Ar] 3d^10 4s^1
```

F-03. ROOT should treat "half-filled/full-filled stability" as shorthand. It is
useful, but it hides the underlying many-electron energy balance.

F-04. Notation order is not filling history. `[Ar] 3d^5 4s^1` and
`[Ar] 4s^1 3d^5` can describe the same occupancy while emphasizing different
conventions.

F-05. NIST/reference data should anchor element-specific configuration claims.
OpenStax is useful for teaching rule boundaries and exceptions.

F-06. The next real evidence step is a worked NIST lookup, not another mnemonic
for exceptions.

## Blocking Items

- B-01. Resolved for draft stage: add Cr/Cu comparison.
- B-02. Resolved for draft stage: add notation-order caution.
- B-03. Deferred: direct NIST query evidence notes.
- B-04. Deferred: exchange/configuration-interaction source.

## Ready To Draft

ROOT-12 can be a short but important case-study paper: rules are useful; data
and many-electron theory decide the edge cases.
