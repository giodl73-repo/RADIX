# WP-SQ-011: Hallmark search and sort traces

## Objective

Measure symbolic work for basic search and sorting algorithms while retaining
packed and wider-radix controls strong enough to remove encoding-only wins.

## In scope

- linear and binary search over four-state symbols;
- stable insertion sort with exact comparison and movement counts;
- stable LSD radix sort over sixteen-bit keys;
- radix-2, packed radix-4, ideal Squarebit radix-4, and packed radix-16;
- distinct binary-cell and Squarebit-cell addressing columns;
- exhaustive small comparison-sort correctness and deterministic larger radix
  fixtures.

## Out of scope

- wall-clock benchmarking or cache simulation;
- production sorting algorithm recommendations;
- native Squarebit comparison, arithmetic, or digit extraction cost;
- device area, energy, error, or timing.

## Preregistered expectations

- storage representation does not change search probes;
- storage representation does not change comparison-sort logical work;
- Squarebit radix-4 ties conventional packed radix-4 except for cell type;
- conventional radix-16 uses fewer passes than radix-4 at the cost of a larger
  counter table.

## Exit gate

- all models agree with standard-library correctness oracles;
- all 1,024 length-five four-state arrays sort correctly;
- packed/Squarebit equivalences and radix pass counts match preregistration;
- role review records null results and representation boundaries;
- strict Rust and repository validation pass.
