# Concept Module: Discrete Architecture Across Scales

## 1. The central question

Nature often looks more categorical than its governing equations. Asteroids
collect in some orbital regions and avoid others. Fluids form jets and coherent
vortices. Driven oscillators lock into preferred frequency ratios. Atoms occupy
discrete quantum states. The visible result in each case can be a set of bands,
shells, gaps, or transitions.

The central question is not “do these pictures resemble one another?” It is:

> Which mathematical structures recur across systems, which mechanisms create
> them, and which observations could distinguish a useful analogy from a new
> physical law?

This framing permits comparison without presuming identity.

## 2. Five levels of a cross-scale claim

| Level | Claim | What it establishes | Minimum evidence |
|---|---|---|---|
| L1 — visual | The patterns look alike. | A candidate analogy | Defined features and a reproducible image comparison |
| L2 — structural | The systems share a mathematical form. | A formal correspondence | Explicit variables, equations, symmetries, and limits |
| L3 — predictive | The correspondence predicts unseen data. | An effective model | Frozen parameters, held-out targets, baselines, and a scoring rule |
| L4 — mechanistic | The same causal architecture generates both patterns. | A cross-system mechanism | Forces or couplings, rates, conservation laws, and failure conditions |
| L5 — ontological | They instantiate the same physics across scales. | A scale-spanning physical identity | L1–L4 plus a dimensionally coherent scale bridge and novel confirmed consequences |

Evidence does not automatically climb this ladder. A spectacular picture can
be strong L1 evidence and zero L3 evidence. A shared differential equation can
support L2 while its coefficients, state variables, boundary conditions, and
causal interpretation remain entirely different.

![Five evidence gates from visual analogy to physical identity](figures/figure-1-analogy-to-mechanism-ladder.svg)

## 3. How continuous laws make discrete-looking worlds

### 3.1 Resonance and phase locking

When interacting motions have commensurate frequencies, a combination of their
phases may librate instead of circulating. The resulting resonant region can
trap trajectories, exclude them, or transport them as system parameters change.
Planetary mean-motion resonances therefore create real bands, gaps, and islands
in orbital phase space without turning an orbit into an atomic energy level.

A literal resonance claim should name at least:

- the oscillating or orbiting variables;
- the driver or coupling;
- the frequency relation;
- the phase quantity that locks or remains coherent;
- the energy-transfer path and damping or escape process.

Without these, “resonance” is a morphological label, not a demonstrated
mechanism.

### 3.2 Stability islands, separatrices, and chaos

Hamiltonian systems can contain regular regions surrounded by chaotic ones.
Invariant tori organize quasiperiodic trajectories; resonances deform or break
some of them; separatrices divide qualitatively different motions. Small
changes near these boundaries can produce abrupt changes in long-term fate.

This is a rigorous sense in which a continuous state space can contain
distinct dynamical regimes. The regimes are classified by trajectory behavior,
not by the eigenvalues of a quantum observable.

### 3.3 Metastability, escape, and “decay”

A body can remain in a long-lived region before perturbations, chaotic
diffusion, resonance sweeping, or encounters carry it across an escape
boundary. An ensemble then has a survival curve and a time-dependent hazard.
Calling this “decay” can be useful if the term is operationally defined.

The analogy becomes a physical radioactive-decay claim only if a model derives
the transition process and rate. An exponential-looking survival curve alone
does not identify quantum tunnelling: many classical stochastic and chaotic
escape processes produce similar statistics, and their hazards need not be
constant.

### 3.4 Discrete scale invariance

Ordinary scale invariance looks similar under any magnification. **Discrete
scale invariance** repeats only under preferred scale ratios and can generate a
geometric sequence or log-periodic structure, for example

\[
R_n = R_0\lambda^n.
\]

This is a genuine mathematical idea, but fitting radii to a geometric ladder
does not by itself identify a cause. A physical model must explain why
\(\lambda\) has that value, which indices should be occupied, how broad each
allowed region is, and what the model predicts before those observations are
seen. Mapping every measured radius to an integer index demonstrates an
assignment rule, not quantization.

### 3.5 Topology as organization, not decoration

Topology becomes useful when it identifies properties preserved under smooth
deformation: winding, connected components, invariant sets, barriers, or
changes in phase-space organization. In orbital dynamics, invariant tori and
separatrices can constrain transport. A proposed new topology must specify the
space, map, invariant, and physical consequence. Merely drawing nested shells
or using the word “topological” supplies none of these.

## 4. Atom and planetary system: exact comparison

| Question | Atomic system | Planetary or small-body system | What can legitimately transfer? |
|---|---|---|---|
| What binds it? | Electromagnetic interaction between charges | Gravity between masses | Both include central inverse-square forces in idealized limits |
| What is the state? | Wavefunction or density operator | Positions and momenta, or a phase-space distribution | State-space and symmetry methods, with different meanings |
| Why discrete? | Boundary conditions and operators with spectra involving \(\hbar\) | Resonance, stability, formation history, encounters, and selection effects | Techniques for classifying modes or regimes—not automatic quantum identity |
| What is a transition? | Quantum evolution, emission, absorption, ionization, tunnelling | Migration, scattering, capture, diffusion, collision, or escape | Rate and survival analysis if mechanisms remain explicit |
| What scatters? | Charged or neutral microscopic particles in a specified potential | Massive bodies under gravity and encounters | Some idealized scattering geometry from central-force mathematics |
| What sets scale? | Masses, charge, \(\hbar\), and electromagnetic constants | Masses, angular momentum, formation environment, and orbital distances | Dimensionless ratios after a justified nondimensionalization |
| What is observed? | Spectra, counts, interference, transition rates | Astrometry, fitted orbits, physical characterization, survey detections | Statistical inference, including instrument and selection models |
| Main confounder | Preparation, environment, detector, decoherence | Survey footprint, detectability, orbit uncertainty, migration history | Explicit observation models and held-out tests |

The inverse-square correspondence is real but limited. The Coulomb and Newtonian
two-body potentials share a radial form, so their idealized trajectories and
scattering relations can be mathematically analogous. Atomic spectra depend on
quantum dynamics, charge coupling, and \(\hbar\); planetary architecture does
not follow from the inverse-square resemblance alone.

## 5. Vocabulary discipline

| Word | Minimum operational meaning in this module | Insufficient use |
|---|---|---|
| shell | A bounded region with an independently specified center, width, and occupancy prediction | A post-hoc line drawn through an object |
| quantized | Outcomes restricted by a defined physical operator or dynamical rule, with forbidden alternatives | Any continuous value rounded or floored to an integer |
| resonance | Coupled motions with a stated frequency relation and phase behavior | Repetition, harmony, or visual spacing alone |
| tunnelling | A derived transition through a classically forbidden region in a specified quantum model | Any rare escape from a stable-looking region |
| decay | A defined population, survival function, transition event, and hazard model | Any loss or historical bombardment episode |
| topology | A named space, map, invariant, and consequence for permitted motion | Nested shapes or robustness in ordinary language |
| state | A reproducible rule assigning a system configuration and its evolution | A descriptive category invented after inspection |

These rules do not prohibit metaphor. They keep the metaphor from silently
doing the work of a mechanism.

## 6. A falsifiable research program

The program is staged so that a useful result can survive even if literal
cross-scale identity fails.

### P1 — Descriptive compression

Freeze the proposed coordinates and parameters, then measure whether they
compress known structure better than conventional orbital coordinates and
equally flexible alternatives. Count every operator, scale, offset, and subset
choice in the search.

**Success:** reproducible compression after multiplicity correction.

**Failure:** the effect vanishes when the full choice process enters the null.

### P2 — Held-out population prediction

Before viewing a held-out or future catalog, specify shell occupancy
probabilities, empty regions, widths, survey selection, and a proper scoring
rule. Compare against gravitational/resonance population models.

**Success:** calibrated predictive gain on detections not used to define the
mapping.

**Failure:** every object receives an integer label but its location was not
predicted probabilistically.

### P3 — Dynamical mechanism

Write the equations that produce the proposed states and transitions. Name the
state variables, units, couplings, conserved quantities, control parameters,
and limiting cases. Derive rather than fit the preferred scale ratio where
possible.

**Success:** simulation from admissible initial conditions generates the
structure and distinct predictions.

**Failure:** the operator classifies final data but supplies no evolution law.

### P4 — Chronology and transition rates

For a “decay” or bombardment claim, preregister a survival distribution,
composition/source mixture, timing uncertainty, and observations independent
of those used to construct the states. Compare with migration, instability,
and declining-flux models.

**Success:** independent chronology favors the predicted hazard and source
signature.

**Failure:** a disputed historical peak is used both to define and confirm the
transition.

### P5 — Cross-scale identity

Only after P1–P4 succeed should a literal micro–macro identity be tested. The
model must provide a dimensionless scale mapping, account for \(\hbar\) and
decoherence or show why they are irrelevant, and make at least one novel
prediction that the effective classical model does not make.

**Success:** the scale bridge explains quantitative facts unavailable to the
classical account.

**Failure:** atomic vocabulary can be removed without changing any calculation.

## 7. Possible outcomes

This research is not forced into “revolution” versus “nonsense.” Valid outcomes
include:

1. **Useful analogy:** the comparison improves intuition but predicts nothing.
2. **Shared mathematics:** the same formal structure organizes different
   mechanisms.
3. **Effective model:** the new coordinates predict data without establishing
   literal quantum behavior.
4. **Supported mechanism:** a causal, dimensioned model outperforms rivals.
5. **No added value:** conventional dynamics explains the pattern as well or
   better after fair complexity accounting.
6. **Not yet executable:** artifacts, versions, observation models, or frozen
   predictions are insufficient for a test.

The first three can be valuable scientific results. Keeping them distinct is
what makes the stronger claims testable.

## 8. Relation to resonance research

Resonance is the strongest established bridge in this topic because it produces
selective, discrete-looking organization in otherwise continuous classical
dynamics. It also supplies a discipline: identify the mode, driver, phase,
energy path, damping, and transition boundary. That same checklist applies to
orbital bands, fluid jets, and coupled oscillators while preventing a shared
word from being mistaken for shared substance.

The broader Resonance program can therefore use macroscopic-atom claims as a
stress test: can the framework preserve a real cross-system mathematical
correspondence while refusing an unsupported physical identity?

## 9. Worked case: IT³

The IT³ material is an audit target inside this framework, not the framework’s
foundation. Its current strongest fair claim is L3: a predeclared arithmetic
operator predicts held-out Solar-System populations better than survey-aware
gravitational/resonance baselines. L4 claims about macroscopic quantum dynamics
and radioactive decay require equations and rates not yet independently
reproduced.

Continue with the [source intake and first findings](../cases/atomic-orbital-architecture/README.md),
the [falsifiable hypothesis](../cases/atomic-orbital-architecture/README.md),
and the [literature map](../cases/atomic-orbital-architecture/README.md).

For concrete derivations and failure boundaries, continue with the
[worked cross-system comparisons](worked-cross-system-comparisons.md).

## 10. Nonclaims

- Similar morphology does not establish a shared cause.
- Classical resonant states are not thereby quantum eigenstates.
- A large catalog does not correct a biased observation process.
- An integer-valued transform does not establish discrete physical states.
- “Macroscopic” does not mean quantum effects are impossible; it means a claim
  of coherent quantum dynamics needs an explicit mechanism and environmental
  account.
- Failure of literal identity would not erase a valid mathematical analogy or
  a useful effective model.
