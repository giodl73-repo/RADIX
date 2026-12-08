# Worked Cross-System Comparisons

## Purpose

This document puts equations beneath the concept ladder. Each comparison asks
four questions:

1. Where does the visible pattern live?
2. What equation produces it?
3. What mathematical feature is genuinely shared?
4. Which observation would show that the analogy has been pushed too far?

The comparisons are deliberately asymmetric. The goal is not to force all
systems into one vocabulary, but to find the strongest correspondence that
survives contact with their actual physics.

![A pattern may live in physical, phase, configuration, or observation space](figures/figure-2-where-the-pattern-lives.svg)

## Comparison 1 — Atomic states and orbital resonance islands

### Atomic side

In a stationary nonrelativistic quantum model, allowed states satisfy an
eigenvalue problem:

\[
\hat H\psi_n = E_n\psi_n.
\]

For a bound Coulomb system, the Hamiltonian, boundary conditions, and quantum
constants yield a discrete spectrum. The orbital image commonly shown for an
atom represents a probability density such as \(|\psi_n(\mathbf r)|^2\), not
the path of a small planet circling a nucleus. Nodes are regions where the wave
amplitude vanishes.

### Planetary side

Near a mean-motion resonance, canonical averaging can reduce part of the
classical orbital dynamics to a pendulum-like Hamiltonian:

\[
H_{\mathrm{res}}(J,\phi)
\approx \frac{a}{2}(J-J_*)^2-\epsilon\cos\phi,
\]

where \(J\) is an action-like coordinate and \(\phi\) is a resonant combination
of orbital angles. Inside the separatrix, \(\phi\) librates; outside, it
circulates. The enclosed region is a resonance island in **phase space**.

This yields discrete-looking categories—trapped, circulating, chaotic,
escaping—even though the classical variables remain continuous. Multiple
resonances can create stable populations and depleted gaps in observed orbital
distributions.

### What is genuinely shared

- Both systems can be formulated through Hamiltonians.
- Boundary or stability structure selects long-lived patterns.
- Symmetry and canonical coordinates simplify the state classification.
- Transitions among regimes can occur under perturbation.

### Where the correspondence stops

| Atomic state | Orbital resonance island |
|---|---|
| Vector or density operator in Hilbert space | Region of classical phase space |
| Energy eigenvalue selected by a quantum operator | Continuous action and energy within a stability region |
| Probability amplitude can interfere | Ensemble density represents uncertainty or population, not generally a coherent matter wave |
| Nodes arise from wavefunction structure | Gaps arise through instability, transport, formation, or observation selection |
| Transition rules involve the quantum coupling and \(\hbar\) | Capture and escape follow changing classical perturbations and phase-space transport |

### Discriminating observation

If the “atomic” model supplies only integer labels for already known orbits,
the resonance account and the quantum account have not been distinguished. A
stronger model must prospectively predict an occupancy distribution, forbidden
region, transition probability, or other feature that a gravitational
resonance model does not predict.

## Comparison 2 — Radioactive decay and classical metastable escape

### Common statistical surface

For an ensemble, define the survival function

\[
S(t)=P(T>t)
\]

and hazard

\[
h(t)=-\frac{d}{dt}\ln S(t).
\]

When the hazard is constant, \(h(t)=\lambda\), survival is exponential:

\[
S(t)=e^{-\lambda t}.
\]

This mathematics is not uniquely radioactive. It describes any memoryless
escape process at the population level.

### Microscopic radioactive side

Radioactive transformation is governed by a quantum Hamiltonian and coupling
to accessible final states. In alpha decay, barrier penetration enters the
transition amplitude. The familiar exponential law is an effective
intermediate-time population behavior, not a complete definition of the
microscopic mechanism.

### Planetary side

A population of small bodies may leak from a long-lived orbital region through
chaotic diffusion, overlapping resonances, slow parameter change, close
encounters, collisions, or resonance sweeping. Depending on phase-space
structure and replenishment, its hazard may be constant, time-varying,
heavy-tailed, or a mixture of several rates.

### The decisive distinction

Matching \(S(t)\) does not identify the transition mechanism. At minimum, a
planetary “decay” model must predict:

- the initial population and membership rule;
- the absorbing or transition boundary;
- the transport process reaching that boundary;
- the hazard shape and its parameter dependence;
- the destination and observable products of escape;
- the effect of changing masses, resonance locations, or perturbation strength.

A classical escape model and a quantum tunnelling model may both look
exponential while responding differently to those interventions.

### Discriminating observation

Measure more than a fitted half-life. Test whether the hazard changes as the
classical control parameters predict, and whether the escaped population has
the orbital, compositional, and chronological signature of the proposed
source. A historical impact pulse alone cannot identify its release mechanism.

## Comparison 3 — Atomic shells, orbital shells, and fluid bands

“Shell” can refer to three different constructions.

### Atomic shell

An atomic shell groups quantum states by quantum numbers and energies generated
by the relevant Hamiltonian. Electron density need not form a thin spherical
surface, especially for orbitals with angular structure.

### Proposed orbital shell

An orbital shell is usually a bounded interval in semimajor axis or another
derived coordinate. It becomes predictive only when its center, width,
occupancy probability, and empty alternatives are specified independently of
the catalog being tested.

A geometric rule such as

\[
R_n=R_0\lambda^n
\]

is a discrete-scale hypothesis. The hard questions are why \(\lambda\) has its
value, why some \(n\) are occupied, how perturbations set widths, and whether
future detections concentrate there after the survey selection function is
applied.

### Fluid band

Oceanic and gas-giant bands are velocity, tracer, temperature, cloud, or
potential-vorticity structures in **physical space**. In rotating turbulence,
a characteristic anisotropization scale is often written schematically as

\[
L_\beta\sim\sqrt{\frac{U}{\beta}},
\]

with velocity scale \(U\) and effective vorticity gradient \(\beta\). This is a
selected scale, not a universal geometric shell ladder. Changing the flow or
rotation changes the expected spacing.

Potential-vorticity staircases provide a stronger analogy to discrete
architecture: relatively mixed regions can be separated by sharp gradients and
jets that inhibit transport. Yet the “steps” are maintained by forcing,
turbulent fluxes, waves, and damping; they are not quantum occupation numbers.

### Transferable question

The scientifically productive transfer is not “are all three shells?” It is:

> What dynamical operator or transport barrier creates preferred regions, sets
> their width, and determines transitions between them?

That question can be asked in every system while permitting different answers.

## Comparison 4 — Rivers, lakes, oceans, and gas giants

These fluid systems form a useful scale ladder because they share conservation
laws but change geometry and dominant balances.

| System | Primary geometry | Major controls | Discrete-looking structures | Memory and transitions |
|---|---|---|---|---|
| River | Open, channelized flow with strong banks and bed | slope, discharge, friction, sediment, obstacles | channels, bars, pools, hydraulic jumps, coherent eddies | travel and storage times; floods reorganize state |
| Lake | Bounded basin | wind, buoyancy, rotation at sufficient scale, basin modes | layers, gyres, fronts, seiches | seasonal stratification and overturning |
| Ocean | Global connected shell with coasts and seafloor relief | wind, buoyancy, tides, rotation, stratification, bathymetry | water masses, currents, fronts, eddies, jets, overturning pathways | hours to centuries of heat and tracer storage |
| Gas giant | Deep rotating, stratified and compressible fluid envelope | internal heat, solar forcing, convection, rotation, waves, magnetic drag at depth | zonal jets, belts/zones, vortices, storms | long-lived jets and vortices; poorly observed deep exchange |

A river **is a current** in the ordinary hydrodynamic sense: a directed bulk
flow of material. But “current” names the motion, not a separate body of water
and not automatically a resonance. Rivers can contain resonant modes, standing
waves, vortices, and density currents, but these must be specified separately.

Large lakes can behave more ocean-like when rotation, stratification, basin
geometry, and long internal-wave scales matter. Small lakes are more strongly
controlled by their boundaries and can mix through their full depth. Large
rivers can sustain stratification, tides, Coriolis deflection, and complex
network storage, especially near deltas, but their through-flow and channel
geometry distinguish them from closed basins and planetary jets.

### Gravity and curved floors

Gravity acts in every entry of the table, but not in the same role. The ocean’s
mass contributes to Earth’s gravity field, while Earth’s much larger gravity
provides the principal vertical restoring acceleration. Pressure grows with
depth; buoyancy organizes density surfaces; sea-surface slopes help drive
geostrophic currents.

The ocean floor is not passive scenery. Ridges, continental slopes, seamounts,
and trenches redirect flow, generate waves, create form stress, modify
potential vorticity, and open or close deep pathways. Because Earth is curved,
rotation and spherical geometry also change with latitude. Gas giants lack a
solid floor at the visible cloud level, so an ocean trench has no literal
Jovian counterpart. The transferable object is the mathematical control a
boundary or effective vorticity gradient exerts, not the name of the feature.

For the full fluid treatment, see [Planetary Fluid Atlas](../cases/ocean-gas-giants/README.md)
and [Shared Conservation Laws, Different Fluid Regimes](../methods/README.md).

## Comparison 5 — The observation can manufacture the architecture

A final “space” must be added to every comparison: observation space. A sensor,
catalog pipeline, or plotting transform maps a physical state to recorded data:

\[
y=\mathcal O(x)+\epsilon,
\]

where \(x\) is the physical state, \(\mathcal O\) is the observation operator,
and \(\epsilon\) includes noise and unresolved variability.

Examples:

- an atomic detector records counts or spectra, not a wavefunction directly;
- an asteroid survey detects objects through sky coverage, brightness, cadence,
  and orbit-fitting requirements;
- satellite altimetry observes sea-surface height, from which currents are
  partly inferred;
- cloud tracking observes tracer motion at particular pressure levels, not the
  entire gas-giant circulation.

Discrete bins, integer transforms, detection thresholds, temporal averaging,
and selected plotting coordinates can all create or sharpen apparent bands.
Therefore every cross-scale comparison needs two models: the dynamics that
generate \(x\), and the observation operator that generates \(y\).

## Synthesis: what we are learning

The recurring object across these systems is not “the atom.” It is a more
general architecture:

```text
continuous state space
  + constraints, forcing, coupling, and boundaries
  + stability and transport structure
  + a finite observation process
  → persistent regions, gaps, transitions, and discrete-looking classes
```

This architecture explains why atomic, orbital, and fluid images can resemble
one another without being physically identical. It also defines a serious
research question: which invariants, reduced equations, and transition laws
survive a change of scale and substrate strongly enough to predict something
new?
