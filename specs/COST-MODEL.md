# Cost Model Specification

Status: frozen for WP-SQ-006A specification review

## Purpose

This specification defines what an algorithm experiment must count before any
Squarebit performance claim is admissible. Counts are model events, not device
measurements.

The key words **MUST**, **MUST NOT**, **SHOULD**, and **MAY** are normative.

## Representation models

An experiment MUST name every representation it uses:

| ID | Model | Minimum meaning |
|---|---|---|
| `B-SEPARATE` | separate binary cells | two logical coordinates are separately addressed |
| `B-PACKED` | packed binary word | coordinates share an ordinary load/store or word operation |
| `B-SIMD` | bit-sliced or SIMD binary | many coordinates execute through an ordinary vector or word primitive |
| `B-RADIX4` | conventional two-bit digit | an ordinary packed radix-4 algorithm |
| `SQ-IDEAL` | ideal Squarebit | one `B^2` cell with atomic full-cell read/write and declared native gates |
| `SQ-MEASURED` | characterized Squarebit | costs come from a named circuit, device, simulator, or measurement packet |
| `MLC4` | scalar four-level cell | four ordered sensing levels on one physical variable |

`SQ-IDEAL` is a hypothesis boundary, not evidence that such hardware exists or
that an operation is cheap.

## Required cost vector

Every run MUST retain the unweighted vector below when applicable:

### Logical work

- input size and information bits processed;
- comparisons and Boolean operations;
- full-symbol and per-axis operations;
- cross-axis operations such as swap, rotation, controlled flip, or guarded
  exchange;
- algorithm passes and critical-path depth;
- temporary symbols and peak auxiliary storage.

### Architectural work

- instructions or abstract machine operations;
- loads, stores, and logical bytes transferred;
- binary cells and Squarebit cells addressed, reported in separate columns;
- full-cell writes and per-axis writes;
- pack, unpack, mask, shift, decode, and routing operations;
- atomic read-modify-write attempts, successes, failures, and retries;
- fences, locks, branches, and synchronization waits.

### Reliability and physical work

- injected faults by class and resulting failures;
- detection, correction, retry, and redundancy overhead;
- latency, energy, area, endurance, and error only when their source model and
  units are declared.

Counts for unlike cells MUST NOT be silently summed as though one binary cell,
one Squarebit cell, and one scalar four-level cell had equal cost.

## Comparison rules

1. Correctness MUST be established before costs are compared.
2. Inputs, outputs, ordering semantics, and success criteria MUST match.
3. A baseline MUST use the strongest conventional packing, vectorization, and
   atomic primitive reasonably applicable to the workload.
4. Setup, conversion, temporary storage, and output materialization MUST be
   included or explicitly amortized over a declared reuse count.
5. A weighted scalar score MUST publish every weight, unit, and sensitivity
   range. The unweighted vector remains canonical.
6. Wall-clock measurements MUST report environment, repetitions, warmup,
   uncertainty, and raw samples. They MUST NOT be described as device results.
7. A Pareto win MUST state which dimensions improve, tie, and regress.

## Reproducibility

Deterministic cases MUST include exact fixtures. Randomized cases MUST retain
the generator, seed, distribution, size, and trial count. Failed, null, and
adversarial cases MUST remain in version control.

## Claim boundary

An `SQ-IDEAL` trace can establish only a logical or ideal-architectural result.
Physical claims require `SQ-MEASURED` or an explicitly parameterized simulated
physical model and matched controls.
