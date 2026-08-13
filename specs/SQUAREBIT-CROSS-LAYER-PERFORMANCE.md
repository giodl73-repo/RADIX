# Squarebit Cross-Layer Performance Projection Specification

Status: **specified** (`WP-SQ-065`)

## Purpose

Project application-level performance from characterized Squarebit device and
operator packets without assuming a two-times speedup from two dimensions.

This is a trace-driven architectural simulation. It is not a cycle-accurate
implementation of an existing CPU and not measured hardware.

## Inputs

The simulator consumes immutable packets:

1. Squaresistor compact-model identity and operating point;
2. native-operator circuit timing, throughput, area, energy, and reliability;
3. conventional matched operator packet;
4. abstract CPU configuration;
5. versioned workload trace;
6. mapping from trace events to micro-operations.

Missing provenance fails the run.

## Machine models

Evaluate:

| ID | Machine |
|---|---|
| `CPU-BINARY` | ordinary scalar/packed binary core |
| `CPU-SIMD` | strongest applicable bit-sliced or SIMD control |
| `CPU-SQ-IDEAL` | ideal Squarebit operators with declared zero-overhead bounds |
| `CPU-SQ-CIRCUIT` | characterized Squarebit circuit packet |
| `CPU-SQ-SENSITIVITY` | parameter sweep, not one selected machine |

All models share workload semantics, memory size, clock policy, and output.

## Abstract CPU packet

Declare:

- clock period or timing-closure rule;
- issue width and execution ports;
- operator latency and reciprocal throughput;
- register count, width, ports, and access latency;
- load/store width and ports;
- cache line, bank, and access policy;
- branch and synchronization costs;
- pack, unpack, mask, shift, and route operations;
- full-cell and per-axis writes;
- atomic retry model;
- memory bandwidth and latency;
- vector/SIMD width for controls.

If a Squarebit circuit lengthens the critical path, either lower the common
clock or place it on a multicycle unit. It may not retain the baseline clock
for free.

## Trace contract

Reuse or extend existing deterministic Squarebit traces. Every trace records:

- logical operation;
- addressed representation;
- dependencies;
- parallelism eligibility;
- memory movement;
- synchronization and retry events;
- output dependency;
- setup and materialization.

The first corpus includes:

- componentwise Boolean workloads;
- search and radix controls;
- state-matrix row/plane workloads;
- guarded and full-cell atomic transitions;
- GF(4) and coding traces;
- LLM grouped-dot traces;
- synthetic operator-density sweeps.

Workloads with known Squarebit null results remain mandatory.

## Scheduling model

Build a dependency DAG of micro-operations. Schedule deterministically subject
to:

- issue width;
- execution-port availability;
- operator latency and throughput;
- register and memory dependencies;
- cache/memory service;
- synchronization;
- clock policy.

Report critical path, total cycles, port occupancy, memory stalls, and exposed
parallelism. Event-count multiplication alone is insufficient when operations
overlap.

## Application speedup

For each trace:

```text
speedup = baseline_cycles / square_cycles
```

Also report Amdahl decomposition:

```text
f_native
native_local_speedup
nonaccelerated_cycles
conversion_cycles
memory_cycles
synchronization_cycles
clock_change
```

The report must reproduce:

```text
overall = 1 / ((1-f) + f/local_speedup)
```

only for a dedicated serial Amdahl fixture. General traces use the DAG
scheduler.

## Required cost vectors

- cycles and critical-path time;
- operator issue and completion counts;
- lane/vector results per cycle;
- loads, stores, bytes, and addressed cells;
- pack/unpack/mask/shift/route work;
- atomic attempts and retries;
- circuit energy;
- active and routed area;
- reliability/correction overhead;
- performance per area and performance per energy as separate ratios.

No area-delay-energy product becomes canonical without a declared use case.

## Sensitivity and break-even

Sweep:

- Squarebit operator delay from 0.5x to 3x matched binary delay;
- reciprocal throughput;
- area and route overhead;
- device and route coupling;
- register/cache access penalties;
- memory bandwidth;
- operator density;
- clock-period impact;
- error/retry overhead.

Emit break-even surfaces showing the maximum Squarebit delay, area, energy, or
coupling compatible with a selected Pareto result.

Do not extrapolate outside the characterized packet without labeling the run
hypothetical.

## Required controls

- packed and SIMD baselines;
- zero native-operator usage, which must tie the common machine;
- all-native synthetic upper bound;
- conversion-dominated failure;
- memory-bound failure;
- clock-regression failure;
- throughput win without latency win;
- operator win erased by routed area;
- reliability overhead reversing a nominal win;
- existing algorithmic null results.

## Promotion rules

- An operator-level win is not an application win.
- An application simulation win is not measured CPU performance.
- A speedup at fixed frequency is invalid when timing closure lowers frequency.
- A throughput win is not a latency win.
- A performance win without routed area, energy, and reliability remains
  incomplete.
- One favorable workload does not establish a general architecture.

## Exit gate for WP-SQ-066

- all packets and traces are immutable and provenance-bearing;
- scheduler fixtures reproduce hand-worked timelines;
- strongest packed/SIMD controls are present;
- speedup decomposes into named causes;
- sensitivity exposes loss regions and null results;
- no unresolved critical or major role finding;
- all repository validation gates pass.
