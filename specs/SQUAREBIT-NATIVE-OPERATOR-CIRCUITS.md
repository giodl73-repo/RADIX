# Squarebit Native-Operator Circuit Specification

Status: **specified** (`WP-SQ-063`)

## Purpose

Determine which Squarebit operations can be implemented as matched vector
circuits and what latency, throughput, area, energy, loading, and routing they
would expose to a processor.

This wave consumes a versioned Squaresistor compact-model packet. It does not
invent device parameters or infer CPU speed directly from transistor count.

## Circuit owner

Conventional complementary logic and matched two-lane CMOS circuits remain the
owner system. A usable vector logic family requires declared pull-up and
pull-down behavior; one n-type Squaresistor is not a complete Boolean gate.

## Required operator library

Model:

| Operator | Required behavior |
|---|---|
| `BUF.XY` | propagate both axes |
| `NOT.XY` | complement both axes |
| `AND.XY` | componentwise AND |
| `OR.XY` | componentwise OR |
| `XOR.XY` | componentwise XOR |
| `FLIP.X`, `FLIP.Y` | complement one axis, preserve the other |
| `SWAP` | route X to Y and Y to X |
| `ROT.R`, `ROT.L` | swap plus one declared inversion |
| `CFLIP.X<-Y`, `CFLIP.Y<-X` | controlled intra-cell XOR |
| `MUX.XY` | select one complete vector |
| `CMP.XY` | full-state equality |

`SWAP` may reduce to routing, but wire length, crossings, capacitance, buffering,
and pin order remain costs. Controlled flip and XOR are not native merely
because the device has two channels.

Atomic storage operations remain outside this combinational circuit wave.

## Matched baselines

For each operator compare:

1. two independently placed conventional gates;
2. one packed ordinary standard-cell implementation when applicable;
3. strongest ordinary shared logic or transistor-level factoring;
4. vector Squaresistor circuit;
5. ideal zero-coupling vector circuit.

Equalize:

- Boolean function;
- drive target;
- output load;
- input slew;
- voltage and temperature;
- fanout;
- required noise margin;
- placement boundary when area is compared.

## Circuit representation

Represent a circuit as a typed directed network of:

- device instances;
- terminals and nets;
- loads and parasitics;
- input waveforms;
- output classifiers;
- optional route segments;
- named shared elements.

The first Rust reference may use characterized timing arcs and effective
capacitance rather than solve transistor differential equations inside every
gate. Every timing arc must trace back to one compact-model packet or a
synthetic fixture.

## Characterization

For every operator retain:

- complete truth table;
- all directed input transitions that can affect output;
- X and Y propagation delay;
- critical output and internal-node slew;
- dynamic and leakage energy;
- input capacitance by pin;
- output drive and load limit;
- transistor/device instances;
- contacted area and routing estimate;
- simultaneous-switching penalty;
- output cross disturbance and temporary invalid vectors.

Report latency and throughput separately. A two-axis result completed at one
latency may offer lane throughput without reducing critical-path latency.

## Native admission rule

An operator may be called **native Squarebit circuit** only when:

- the circuit accepts and produces the vector contract directly;
- it does not unpack to two ordinary binary wires outside its declared cell
  boundary;
- every duplicated binary subcircuit is counted;
- it has a characterized implementation packet;
- its matched cost vector is retained.

Native does not mean faster. A native operator may lose.

## Speedup surfaces

For each operator produce:

```text
latency_ratio    = baseline_latency / square_latency
throughput_ratio = square_vectors_per_cycle / baseline_vectors_per_cycle
area_ratio       = square_area / baseline_area
energy_ratio     = square_energy / baseline_energy
```

No single score combines these ratios. Emit Pareto classifications across
coupling, load, route, and drive sweeps.

## Required negative controls

- a vector device with two outputs but no area sharing;
- perfect device sharing followed by duplicated sense and routing cost;
- zero device coupling with realistic route coupling;
- one-output scalar dual-gate logic;
- a case where vector throughput improves but clock period worsens;
- a case where `SWAP` routing dominates logic.

## Exit gate for WP-SQ-064

- all operators match exhaustive truth tables;
- every cost traces to a device/circuit parameter packet;
- strongest ordinary factored controls are present;
- no operator receives a speed claim from transistor count alone;
- no unresolved critical or major role finding;
- all repository validation gates pass.
