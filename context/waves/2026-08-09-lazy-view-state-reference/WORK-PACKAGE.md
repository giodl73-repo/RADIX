# WP-SQ-034: lazy state view reference

## Objective

Implement both granular lazy-view policies and prove their bounded semantic,
cache-validity, and storage-accounting behavior.

## In scope

- row-primary cached planes and plane-primary cached rows;
- demand fills and direct hits;
- changed-slice invalidation and opposite write allocation;
- initial, peak, and final representation bits;
- ordered observations and canonical final state;
- exhaustive two-by-two valid operation pairs.

## Out of scope

- capacity, eviction, replacement, prediction, or automatic policy choice;
- warm-start probability or real workload distributions;
- concurrency, atomicity, persistence, or crash consistency;
- runtime, generated instructions, device, reduced-defect, or novelty claims.

## Exit gate

- both policies match the admitted eager semantic reference;
- every valid small operation pair is exhaustive;
- every retained cache slice is checked after every operation;
- miss, hit, fill, allocation, invalidation, and occupancy fixtures pass;
- invalid programs return no trace;
- strict Rust, repository, and role gates pass.
