# WP-SQ-006A: Algorithm bakeoff specifications

## Objective

Pre-register the claims, controls, metrics, correctness oracles, and
falsification rules for Squarebit hallmark-algorithm experiments.

## In scope

- claim ladder and architecture baselines;
- multidimensional atomicity semantics;
- Squareword lane arithmetic, carry, complex operators, and atomicity boundary;
- vector cost accounting;
- search and sorting benchmark contracts;
- later-track contracts for sets, graphs, state machines, and faults;
- two role reviews: plan review and specification review.

## Out of scope

- Rust trace engine or algorithm implementation;
- wall-clock performance results;
- device energy, area, or latency values;
- novelty or physical-superiority claims.

## Exit gate

- formal, architecture, algorithm, methodology, reliability, ISA, notation,
  numeracy, and provenance roles have no unresolved critical or major finding;
- atomic operations have explicit linearizability and memory-order boundaries;
- each hallmark has a correctness oracle and strongest known baseline class;
- all defers name a later work package;
- no implementation code is admitted by this wave.
