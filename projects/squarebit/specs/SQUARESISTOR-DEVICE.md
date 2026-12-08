# Squaresistor Vector-Output Device Specification

Status: **specified** (`WP-SQ-061`)

Evidence state: **hypothesized**

## Purpose

Define the smallest physical transistor-like primitive that would expose one
Squarebit as two independently controlled electrical dimensions rather than
one four-level scalar output.

This specification freezes terminals, transfer behavior, independence metrics,
matched controls, characterization, and falsification conditions before compact
modeling, TCAD simulation, circuit design, or fabrication.

## Terms and scope

- **Squarebit**: the abstract product state `(x,y) in B^2`.
- **Squaresistor** or **SquareFET**: a volatile vector-output switching device
  with separate X and Y control and sense paths.
- **Squarecell**: a future retained-state cell built from or around one or more
  Squaresistors.

V1 specifies the Squaresistor only. A transistor is not itself assumed to
retain a bit. Latches, SRAM-like feedback, nonvolatile state variables, array
selection, and memory peripherals require separate specifications.

## Owner system and contribution

Conventional CMOS transistors and matched two-transistor circuits remain the
working owner system.

Squarebit contributes one missing device contract:

```text
two binary gate controls
+ two separately observable channel responses
+ shared physical infrastructure
-> one exposed electrical current vector (Ix, Iy)
```

The proposal does not replace CMOS device physics, fabrication rules, compact
models, standard cells, or memory design.

## V1 terminal contract

The logical terminals are:

| Axis | Control | Supply/current path | Sense |
|---|---|---|---|
| X | `GX` | `SX -> DX` | `IX` at `DX` |
| Y | `GY` | `SY -> DY` | `IY` at `DY` |

V1 permits `SX` and `SY` to share one physical source region or supply node.
`DX` and `DY` must remain separately observable. The channels may share body,
substrate, thermal environment, fabrication steps, and footprint.

Optional terminals such as body bias, back gate, shield, or calibration gate
must be reported and included in area, routing, and energy costs.

A device with two gates but only one scalar drain current is not V1-conforming.
It is a dual-input transistor or multilevel device, not a directly readable
Squarebit.

## Digital transfer contract

Declare low and high gate-voltage ranges:

```text
GX in {VX0, VX1}
GY in {VY0, VY1}
```

and per-axis current decision thresholds `TX` and `TY`.

For all four input combinations:

| `GX` | `GY` | Required X classification | Required Y classification |
|---:|---:|---:|---:|
| 0 | 0 | `IX < TX` | `IY < TY` |
| 1 | 0 | `IX >= TX` | `IY < TY` |
| 0 | 1 | `IX < TX` | `IY >= TY` |
| 1 | 1 | `IX >= TX` | `IY >= TY` |

This table defines a current vector. It must not be replaced by one ordered
conductance ladder.

V1 does not require X and Y to have identical currents, thresholds, geometry,
or polarity. Asymmetry must be declared and measured.

## Product-state independence

Let `IXxy` and `IYxy` be the settled axis currents under digital input
combination `(x,y)`.

Define direct swings:

```text
DX0 = abs(IX10 - IX00)
DX1 = abs(IX11 - IX01)
DY0 = abs(IY01 - IY00)
DY1 = abs(IY11 - IY10)
```

and cross-axis disturbances:

```text
CXY0 = abs(IX01 - IX00)
CXY1 = abs(IX11 - IX10)
CYX0 = abs(IY10 - IY00)
CYX1 = abs(IY11 - IY01)
```

Report normalized disturbance:

```text
rhoXY = max(CXY0,CXY1) / min(DX0,DX1)
rhoYX = max(CYX0,CYX1) / min(DY0,DY1).
```

A zero or nonfinite direct swing fails characterization. `rho` is reported as
a measured ratio, not assumed zero.

Functional conformance requires that one fixed `TX` and one fixed `TY`
classify every characterized four-state sample correctly. Architectural
promotion additionally requires the full disturbance and noise-margin vectors
to be no worse than matched controls or to expose a declared Pareto trade.

No unsourced universal `rho` threshold is imposed in V1. Each simulation or
fabrication work package must predeclare its maximum acceptable disturbance
from the matched control's measured margin and variation distribution.

## Candidate V1 geometry

The first geometry to model is a **stacked twin-channel vector FET**:

- two vertically stacked nanosheet or nanowire channels;
- one independently driven gate-all-around region per channel;
- separate drain contacts and sense paths;
- a shared source region when process and isolation constraints permit;
- shared body, well, thermal environment, and cell boundary;
- explicit electrostatic and parasitic coupling between channels.

The X and Y names describe logical dimensions, not required horizontal and
vertical physical directions.

This geometry is a candidate because independently controlled stacked or
segmented nanowire transistors and polarity/control-gate devices are established
precedents. Those precedents usually produce one scalar current or cascaded
logic; they do not establish the Squarebit vector-output contract.

Crossed planar channels, ferroelectric-plus-channel devices, spin/charge
devices, and nonvolatile two-variable structures remain comparison candidates,
not interchangeable V1 implementations.

## What may be shared

Potential value comes only from measured sharing. Report separately whether the
candidate shares:

- source diffusion or contact;
- body, well, substrate, or isolation region;
- gate stack deposition or patterning steps;
- local power routing;
- selection devices;
- sense amplifier references or timing;
- thermal path;
- cell boundary and placement whitespace.

Sharing that creates another complete contact, shield, selector, calibration
loop, or sense amplifier must be charged. If the second axis requires
approximately another complete transistor and route, the density proposition
is a null result.

## Matched controls

Every device or circuit study must include:

1. **Two separate transistors** in the same process, with matched total channel
   width, drive target, contacts, and two separately sensed outputs.
2. **One independently driven dual-gate single-channel transistor**, reporting
   its scalar output and inability or ability to distinguish `01` from `10`.
3. **One scalar four-level sensing model** when density or sensing claims are
   made.
4. **One ideal uncoupled vector model** to isolate losses caused by physical
   coupling.

For retained Squarecell work, matched 2-bit SRAM, nonvolatile, and scalar
four-level memory cells become additional mandatory controls.

## DC characterization

For process, voltage, and temperature points declared before results, retain:

- full `IX(GX,GY)` and `IY(GX,GY)` surfaces;
- all four digital operating points;
- per-axis on/off ratio, threshold voltage, subthreshold slope, leakage, and
  output resistance;
- direct transconductance `dIX/dGX`, `dIY/dGY`;
- cross transconductance `dIX/dGY`, `dIY/dGX`;
- `rhoXY` and `rhoYX`;
- noise margins and decision thresholds;
- static power for every input state;
- device asymmetry and mismatch.

Plots without raw tabular values are insufficient.

## Transient characterization

Exercise all directed transitions among the four input combinations, including
simultaneous and staggered gate changes. Retain:

- X and Y propagation delay;
- rise and fall time;
- dynamic energy by gate, channel, and shared node;
- overshoot, charge sharing, and temporary misclassification;
- disturbance of an unchanged axis when the other toggles;
- simultaneous-switching penalty;
- recovery time and any hysteresis.

The natural Hamming distance between states is not assumed to predict energy.

## Variation, faults, and reliability

Sweep or measure:

- gate length, channel dimensions, dielectric thickness, work function, and
  contact resistance;
- supply and threshold variation;
- thermal gradients and self-heating;
- random telegraph noise and low-frequency noise when modeled;
- direct-axis failures, cross-axis disturbance, and correlated failures;
- aging, bias-temperature instability, hot-carrier effects, and endurance when
  applicable.

Produce a four-by-four classification confusion matrix and a directed
transition-disturbance matrix. Per-axis and correlated errors remain separate.

## Area and peripheral accounting

Report:

- active device area;
- contacted device footprint;
- gate and drain routing tracks;
- isolation and shielding;
- selectors, level shifters, calibration, and sense circuitry;
- standard-cell or array pitch impact;
- total area relative to two matched transistors.

A smaller active material region is not a density result when contacts or
routing dominate.

## Native-operation boundary

A V1 Squaresistor provides a vector switch, not every Squarebit algebra gate.

Componentwise CMOS gates may be built from complementary vector devices if the
two channels remain parallel through the circuit. `SWAP`, rotation, guarded
axis exchange, and controlled flip require separately specified circuits or
device coupling. They are not native merely because the cell has two axes.

## Modeling ladder

Evidence advances in this order:

1. **D0 compact coupled model**: two calibrated transistor channels plus
   explicit cross-capacitance, body, contact, and thermal coupling.
2. **D1 3-D device simulation**: declared materials, geometry, mesh,
   transport equations, boundary conditions, and convergence.
3. **D2 fabricated test structure**: terminal-level DC, transient, variation,
   and disturbance measurements.
4. **D3 matched circuit**: inverter, componentwise gate, or sense circuit
   against two-transistor controls.
5. **D4 array/CPU projection**: routing, yield, ECC, peripherals, and workload
   replay.

A later rung cannot promote an earlier one retroactively.

## V1 falsification conditions

The candidate Squaresistor fails the vector-device proposition when any of the
following holds under its declared operating envelope:

- `DX` and `DY` cannot be sensed separately;
- no fixed pair of thresholds classifies all four combinations;
- toggling one gate removes the other axis's decision margin;
- the second channel requires an effectively complete second device,
  independent routing, and independent peripherals with no measured sharing;
- shared infrastructure causes a worse area, energy, latency, or reliability
  vector than two matched transistors without a compensating declared benefit;
- `01` and `10` are distinguishable only as scalar current levels through one
  output;
- process variation or coupling collapses the four-state confusion matrix;
- required calibration or correction consumes the proposed advantage.

A failed candidate geometry does not falsify all physical realizations of
`B^2`; it falsifies that geometry under the tested assumptions.

## Required first experiment

WP-SQ-062 must implement a Rust parameterized compact model, not a second
semiconductor simulator:

- two conventional transistor transfer models remain the owner components;
- explicit source, body, capacitive, thermal, and sense coupling terms are
  added around them;
- zero coupling exactly reproduces two independent control transistors;
- scalar-output collapse is retained as a negative control;
- four-state DC and all directed transient transitions are emitted;
- matched area and peripheral parameters remain symbolic unless sourced.

The compact model tests which coupling and sharing ranges could be interesting.
It cannot validate a material stack or fabrication claim.

## Exit gate for WP-SQ-062

- terminal and state contracts are executable without reinterpretation;
- zero-coupling and scalar-output controls behave exactly as specified;
- all four states and directed transitions are characterized;
- sensitivity ranges identify where independence and sharing coexist;
- no unresolved critical or major role finding;
- all repository validation gates pass.
