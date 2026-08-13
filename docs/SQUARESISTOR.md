# Squaresistor: A Vector-Output Transistor Concept

Evidence state: **hypothesized**

A conventional transistor maps gate voltage to one principal channel current.
A Squaresistor asks whether one contacted device footprint can instead expose:

```text
(GX, GY) -> (IX, IY)
```

with X and Y remaining separately controlled and sensed.

## The proposed innovation

Dual-gate transistors, multigate FETs, ambipolar devices, reconfigurable
transistors, and multilevel memories already exist. The proposed distinction is
the complete product-state contract:

- two binary control axes;
- two separate output observables;
- partial activation of either axis;
- simultaneous activation of both;
- measured sharing of physical infrastructure;
- explicit cross-axis disturbance.

One scalar current controlled by two gates is not enough. It may implement a
logic function or four ordered levels, but it does not directly expose the
vector `(IX,IY)`.

## First candidate

The first candidate is a stacked twin-channel device:

```text
             DX -> IX
          [ channel X ]
GX  --->  [ gate X    ]
             shared source/body
GY  --->  [ gate Y    ]
          [ channel Y ]
             DY -> IY
```

The drawing is a contract sketch, not a fabrication layout. A real design must
name channel materials, dimensions, gate stacks, isolation, contacts, body
connection, parasitics, thermal path, and process sequence.

Separate drains are intentional. If both channels collapse into one drain
current, `01` and `10` require scalar-level discrimination or time-multiplexed
probing and lose the V1 vector-output property.

## Closest precedents

- Heinzig et al.,
  [Reconfigurable Silicon Nanowire Transistors](https://doi.org/10.1021/nl203094h),
  *Nano Letters* 12, 119-124 (2012), demonstrates independently controlled
  gate regions for polarity and transport reconfiguration.
- Li et al.,
  [Cascaded Logic Gates Based on High-Performance Ambipolar Dual-Gate WSe2 Thin Film Transistors](https://arxiv.org/abs/2305.01790),
  demonstrates dual-gate control and cascaded logic in an ambipolar 2-D
  transistor.
- Independently controlled stacked and segmented nanowire MOSFETs demonstrate
  that multiple gate regions or channels can share a nanowire or vertical
  footprint.

These are analogues, not evidence that a vector-output Squarebit device already
exists or wins a matched comparison.

## Why sharing matters

Two completely independent channels, contacts, routes, and sense amplifiers are
simply two transistors with a new name. The useful design space begins when a
candidate shares something expensive without losing independent margins:

- source contact or diffusion;
- body or well;
- vertical footprint;
- local power route;
- fabrication steps;
- selection or sensing infrastructure.

Every shared element is also a coupling path. The central device question is
therefore:

> How much structure can X and Y share before the product state collapses?

## Logic versus memory

A Squaresistor is initially a volatile switching primitive. A retained
Squarecell would need feedback or a nonvolatile state mechanism and adds
retention, write disturbance, endurance, and array-selection questions.

Likewise, a vector transistor does not automatically implement `SWAP`,
rotation, or controlled flip. Those operations require circuit topologies or a
demonstrated physical coupling mechanism.

The normative device contract and falsification rules are in
[`specs/SQUARESISTOR-DEVICE.md`](../specs/SQUARESISTOR-DEVICE.md).

## Current executable boundary

WP-SQ-062 now adds a bounded Rust D0 compact-model reference in
`src/squaresistor_compact.rs` with the CLI
`src/bin/squaresistor_compact_report.rs`. It wraps ordinary owner-channel
transfer functions with declared shared-source, body, thermal, static-gate,
and capacitance-matrix coupling. Transient steps retain the shared-source node
as an explicit backward-Euler state rather than only reporting its charge, then
emit the four DC states, all 12 directed transitions, matched controls, and a
canonical synthetic text report.

Those packets are synthetic deterministic fixtures only. The compact model is
simulated evidence, not TCAD, SPICE, fabrication, or calibrated silicon.
