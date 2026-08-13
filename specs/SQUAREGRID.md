# SquareGrid Topology Specification

Status: frozen for WP-SQ-012 specification review

## Scope and capacity

`SquareGrid<W,H>` contains `W*H` Squarebits and exactly `2*W*H` information
bits. `W` and `H` MUST be positive. It defines logical rectangular topology,
not physical placement, routing, memory technology, or performance.

`SquareByte` is `SquareGrid<2,2>` and contains eight bits. `SquareWord<N>` is
the linear `SquareGrid<N,1>` specialization with extra lane-arithmetic rules.

## Coordinates

- The logical origin is `(row=0,column=0)`.
- Row and column are spatial indices; X and Y remain local cell coordinates.
- Column increases rightward in canonical diagrams.
- Algorithms MUST use indices rather than visual words when orientation matters.
- No serialization order exists unless explicitly requested.

## Boundaries

Every neighborhood operation MUST select `FIXED(value)`, `CLAMP`, `WRAP`,
`REJECT`, or `PARTIAL`. Boundary policy is part of the operation and cannot be
a hidden benchmark default.

## Primitive classes

### Plane operations

Boolean operations apply to X, Y, or both planes. Traces distinguish cells
visited from cells changed.

### Geometry operations

`TRANSPOSE`, `ROTATE_GRID`, `REFLECT_ROWS`, `REFLECT_COLUMNS`, `SHIFT_ROW`, and
`SHIFT_COLUMN` permute cell locations. `ROTATE_CELL` changes local state. A
combined operation names both transformations.

### Neighborhood operations

Gather, reduction, stencil, and propagation name offsets, boundary policy,
local gate, update schedule, and whether reads observe the old grid or in-place
intermediates.

### Serialization

`ROW_MAJOR`, `COLUMN_MAJOR`, `MORTON`, and custom paths convert topology to a
linear sequence. Conversion cost is charged unless both controls natively use
the same layout.

## Carry modes

There is no default two-dimensional integer. Arithmetic modules MUST define a
dependency graph or a carry-free representation. Initial typed modes are:

- `ROW_LANES`;
- `COLUMN_LANES`;
- `SERIAL(path)`;
- `WAVEFRONT`;
- explicitly specified `CARRY_SAVE` or `RESIDUE` modes.

Numeric modes MUST NOT overload Boolean grid operations.

## Atomicity boundaries

`ATOMIC_CELL`, `ATOMIC_ROW`, `ATOMIC_COLUMN`, `ATOMIC_TILE<w,h>`, and
`ATOMIC_GRID` are distinct contracts. No larger guarantee follows from atomic
cells. Wider contracts require their own linearizability, progress, ordering,
failure, and baseline specifications.

## Cost-vector additions

Topology traces add cells read/written by plane, neighbor links traversed,
horizontal/vertical/diagonal transfers, serialization operations, routing
distance, communication rounds, critical path, boundary work, and aggregate
synchronization. Physical distance requires a declared placement model.

## First benchmark suite

1. 2-by-2 `SquareByte` transpose, reflection, and rotation.
2. X/Y plane Boolean operations versus packed bitplanes and SIMD.
3. Grid rotation with and without local-cell rotation.
4. Orthogonal and Moore-neighborhood reductions under every boundary policy.
5. Bitboard shifts and image dilation/erosion.
6. Cellular-automaton steps using old-grid and in-place schedules.
7. Row, column, Morton, and wavefront traversal.
8. Row-carry, column-carry, and row-major serialization as different modes.

## Admission gate

No grid code is admitted until role review confirms capacity, coordinates,
boundaries, schedules, serialization, carry, atomicity, and physical-claim
boundaries.
