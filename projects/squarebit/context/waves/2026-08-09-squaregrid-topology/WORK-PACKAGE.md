# WP-SQ-012: SquareGrid topology specification

## Objective

Define two-dimensional aggregate topology without flattening it silently or
confusing local X/Y state with spatial row/column.

## In scope

- `SquareGrid<W,H>` capacity and coordinates;
- `SquareByte = SquareGrid<2,2>`;
- linear `SquareWord<N>` as a specialization;
- boundaries and update schedules;
- plane, geometry, neighborhood, propagation, and serialization operations;
- explicit carry and larger-atomicity modes;
- topology-first benchmarks and role review.

## Out of scope

- Rust grid implementation;
- physical placement, interconnect, circuit, or device layout;
- default two-dimensional number system;
- performance or density result.

## Exit gate

- capacity and terminology pass formal and information review;
- carry, serialization, boundary, and update schedule are never implicit;
- spatial suite includes packed-bitplane and SIMD controls;
- per-cell and aggregate atomicity remain distinct;
- no unresolved critical or major role finding.
