# WP-SQ-059: exact additive-fit scaling specification

## Objective

Freeze a provably equivalent face-separated search that removes impossible
weak triples and can reconnect the exact K4 fitter to K5.

## In scope

- unique-value compression with lower-ordinal tie preservation;
- symmetric nearest-threshold geometry;
- separate interior, middle-, paired-, and all-coincident searches;
- exact unconstrained clustering bounds;
- exhaustive-oracle equivalence and a single-thread performance gate.

## Out of scope

- Lloyd, local, stochastic, or calibration-aware fitting;
- weakening global-optimum language;
- model inference, kernels, devices, or physical claims;
- using parallel hardware to hide a failed per-group algorithm.

## Deletion target

Remove production dependence on cubic weak-triple enumeration while retaining
it as the explicit correctness oracle.

## Exit gate

- exact geometry and canonical ties are frozen;
- equivalence controls cover synthetic, random, and all K4 groups;
- performance thresholds are stated before implementation;
- no unresolved critical or major role finding.
