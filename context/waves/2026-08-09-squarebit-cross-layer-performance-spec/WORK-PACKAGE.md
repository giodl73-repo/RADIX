# WP-SQ-065: cross-layer performance specification

## Objective

Freeze provenance-bearing operator packets, abstract CPU controls, trace
scheduling, Amdahl decomposition, sensitivity, and application-level claim
boundaries.

## In scope

- binary, packed/SIMD, ideal Squarebit, and characterized Squarebit machines;
- dependency-aware micro-operation scheduling;
- existing positive, negative, and null-result workload traces;
- cycles, time, throughput, memory, energy, area, and reliability vectors.

## Out of scope

- claiming an existing commercial CPU;
- fixed-frequency assumptions when timing changes;
- measured hardware performance;
- one universal speedup.

## Exit gate

- scheduler and provenance controls are complete;
- packed/SIMD baselines are mandatory;
- speedups decompose into named causes and loss regions;
- no unresolved critical or major role finding.
