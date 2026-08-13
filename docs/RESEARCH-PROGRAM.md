# Research program

## Core question

Can a physical cell with independently addressable binary dimensions
outperform both two binary cells and one scalar multilevel cell?

## Competitors

1. **Binary pair:** two physical cells, one binary coordinate each.
2. **Scalar four-level cell:** one physical coordinate divided into four
   distinguishable levels.
3. **Squarebit:** one cell with two independently writable and readable binary
   coordinates.

## Required measurements

- physical area including peripheral sensing and writing;
- stored information per cell and per unit area;
- read latency and write latency;
- read energy and write energy;
- endurance and retention;
- state-separation and bit-error rate under noise and drift;
- cross-axis write disturbance and read cross-talk;
- cost of partial writes;
- throughput of simultaneous componentwise operations;
- gate cost for swap, rotation, and controlled flip;
- error-correction overhead.

## First software experiments

1. Verify the algebraic laws for arbitrary dimension.
2. Compare binary and Gray traversal by number of coordinate flips.
3. Model scalar four-level noise against two-axis binary-threshold noise under
   declared equal-energy and equal-range constraints.
4. Benchmark tagged values `(payload, status)` with and without unpacking.
5. Compare native and emulated rotation, swap, and controlled-flip circuits.
6. Evaluate four-valued evidence propagation on inconsistent inputs.
7. Add `GF(4)` as a separately typed arithmetic mode and test coding examples.

## First device experiment

The first physical candidate is not a retained memory cell. It is a volatile
vector-output Squaresistor with two independently driven channel controls and
two separately sensed currents. A stacked twin-channel geometry is the first
compact-model target. It must be compared with two matched transistors, one
dual-gate scalar-output transistor, one scalar four-level model, and an ideal
uncoupled vector control.

The normative terminal, disturbance, area, transition, and falsification
contract is in `specs/SQUARESISTOR-DEVICE.md`.

## Falsification conditions

The physical Squarebit proposition weakens or fails if:

- the second dimension requires approximately another complete cell;
- axis cross-talk destroys binary-like noise margins;
- independent writes require read-modify-write of the whole cell;
- peripheral circuitry removes the density or energy gain;
- native geometric gates cost as much as unpacking into binary lanes;
- error correction exceeds the benefit of the extra state dimension.

Negative results remain useful: they locate which proposed advantage belongs
only to notation and which survives as architecture or physics.
