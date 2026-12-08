# Squaresistor Compact Coupled-Device Model Specification

Status: **specified for WP-SQ-062**

Evidence state on completion: **simulated**, limited to the declared compact
model.

## Purpose

Build the first executable electrical model of the V1 Squaresistor contract
without pretending to perform TCAD or predict a fabricable material stack.

The model wraps two conventional transistor-channel transfer functions with
explicit shared-source, gate, capacitive, body, and thermal coupling. It maps
gate-voltage waveforms to the current vector `(IX,IY)` and produces parameters
for later circuit simulation.

## Implementation boundary

All executable work is Rust.

The model is:

- deterministic;
- dependency-light;
- offline;
- parameterized in SI units;
- suitable for sensitivity analysis;
- not a SPICE replacement;
- not a semiconductor transport solver;
- not calibrated unless a later work package supplies measured or sourced
  coefficients.

## Owner channel

Each axis begins as an independently parameterized conventional channel:

```text
Iaxis = F(VGS, VDS, temperature, channel_parameters).
```

V1 uses one declared continuous alpha-power transfer model with:

- threshold voltage;
- off current;
- subthreshold slope factor;
- drive coefficient;
- above-threshold exponent;
- channel-length modulation;
- source/drain series resistance;
- input, output, and Miller capacitance;
- nominal temperature.

The exact equations, continuity point, units, and numeric solution tolerances
must be versioned in the Rust API and result report. Alternate owner transfer
functions require a new schema identity.

## Coupled operating point

For applied inputs `VGX`, `VGY`, drain supplies, load state, body bias, and
ambient temperature, solve:

```text
VGX_effective = VGX - VS_shared + KXY*(VGY - VY_reference) + KBX*VB
VGY_effective = VGY - VS_shared + KYX*(VGX - VX_reference) + KBY*VB

VS_shared = RS_shared*(IX + IY)

Tdevice = Tambient + Rthermal*(PX + PY)
```

where omitted coupling coefficients are exactly zero.

The nonlinear solve uses a declared deterministic iteration limit, residual
tolerance, and failure result. Nonconvergence is not replaced by the last
iterate.

`KXY` and `KYX` are phenomenological threshold-control terms, not claims of a
specific physical mechanism.

## Dynamic model

The terminal charge model uses the capacitance matrix:

```text
      [ CXX  CXY ]
C  =  [ CYX  CYY ]
```

plus declared drain/load capacitances and shared-source capacitance.

For transient steps the shared source node is an explicit dynamic state. With
backward-Euler integration over one step `dt`, solve the operating point
together with:

```text
Cshared * (VS[n] - VS[n-1]) / dt + VS[n] / RS_shared = IX[n] + IY[n].
```

Handle limits explicitly:

- `Cshared = 0` reduces exactly to the resistive DC relation
  `VS[n] = RS_shared * (IX[n] + IY[n])`;
- `RS_shared = 0` is an ideal ground connection and reduces to `VS[n] = 0`
  regardless of `Cshared`;
- `RS_shared = 0` and `Cshared = 0` reduce to `VS[n] = 0`.

For piecewise-linear gate waveforms, integrate settled-current and displacement
current contributions with one declared fixed-step or adaptive deterministic
method. Report:

- time step history;
- convergence;
- `IX(t)` and `IY(t)`;
- `VS(t)`;
- gate and drain charge;
- energy by terminal and shared element;
- threshold-crossing times;
- temporary classification errors.

The supplied-energy total is the sum of gate and drain terminal work. Report
shared-source branch work separately as an internal partition; do not add it
again to the supplied total.

The matrix must be physically admissible under the model's declared condition.
Negative capacitance is prohibited unless a separately sourced ferroelectric
model is introduced.

## Parameter packet

Every run names:

```text
ChannelX
ChannelY
StaticCoupling
CapacitiveCoupling
SharedSource
BodyCoupling
ThermalCoupling
Loads
VoltageWaveforms
Temperature
SolverSettings
```

Missing parameters fail. Defaults may exist only in an explicitly named
synthetic fixture profile and may not be described as representative silicon.

## Required controls

### Independent pair

Set every coupling and shared element to zero. The vector result must equal two
separately evaluated owner channels exactly within solver tolerance.

### Shared infrastructure without cross gate

Enable shared source, body, thermal, and load terms while keeping `KXY=KYX=0`.
This isolates disturbance caused by sharing rather than direct gate coupling.

### Scalar collapse

Combine `IX` and `IY` into one declared scalar current. Demonstrate that equal
or overlapping `01` and `10` currents cannot satisfy the V1 separate-output
contract without additional sensing assumptions.

### Matched separate transistors

Use the same channel parameters, loads, supplies, and output classification
requirements without shared coupling.

## Sweep matrix

The first synthetic sweep spans:

- direct-channel asymmetry;
- `KXY` and `KYX`, including sign;
- shared-source resistance;
- cross capacitance;
- body coupling;
- shared thermal resistance;
- output load asymmetry;
- input slew and skew;
- supply and temperature;
- process-like threshold and drive variation.

Grid points are fixed before results. A later Monte Carlo wave must freeze its
distribution and seed separately.

## Outputs

For each point retain:

- all four DC current vectors;
- direct swings and cross disturbances;
- `rhoXY` and `rhoYX`;
- fixed-threshold classification result;
- static power;
- every directed digital transition;
- delay, energy, overshoot, and unchanged-axis disturbance;
- solver iterations and residual;
- comparison with the matched independent pair.

Emit a canonical text report with schema version, complete parameters, raw
values, and no automatic weighted winner.

## Admission gates

The compact model passes only if:

- zero coupling reproduces the independent pair;
- X/Y symmetry holds when all axis parameters are exchanged;
- current and energy remain finite and unit-consistent;
- decreasing coupling cannot increase a coupling-only disturbance fixture;
- scalar collapse cannot masquerade as separate outputs;
- all 12 directed nonidentity state transitions and four static states are
  retained;
- invalid parameters and nonconvergence fail explicitly.

## Claim boundary

A favorable parameter range means only that the abstract coupled model contains
a region where sharing and independent classification coexist. It does not show
that the parameters are physically achievable, manufacturable, reliable, or
faster than CMOS.

## Exit gate

- implementation and tests satisfy every control;
- role review includes device physics, process integration, analog sensing,
  reliability, and hardware implementation;
- no unresolved critical or major finding;
- all repository validation gates pass.
