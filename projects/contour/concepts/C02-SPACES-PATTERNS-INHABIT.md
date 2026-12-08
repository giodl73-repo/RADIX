# C02 — The Spaces Patterns Inhabit

**Registry state:** `concept-ready` (orientation backfilled; no demotion)

**Traversal state:** orientation and standard role review complete

**Evidence ceiling:** L2 formal and representational framework. Correctly
naming a space prevents category errors; it does not prove that a displayed
pattern is natural, coherent, predictive, or mechanistically shared.

## Plain-language question

When two pictures contain similar bands, islands, shells, gaps, clusters, or
trajectories, are those forms located in ordinary space, in the possible states
of a system, among model parameters, in a spectrum, or only in processed data?

## Scope

C02 identifies the carrier space of a pattern and the mappings used to display
it. It defines the meanings of point, distance, neighborhood, boundary,
trajectory, density, and dimension within that space. Its central rule is:

> A visual form inherits scientific meaning from its carrier space and mapping,
> not from its shape alone.

C02 does not choose a structure selector, establish a shared mechanism, or
fully specify a sensor. C03 handles observation operators; C04 controls evidence
level; C05 maps comparisons; selector modules test dynamics.

![Atlas of spaces in which patterns can live](figures/figure-c02-space-atlas.svg)

## Conventional mathematical baseline

Let a modeled system state be `x` in a state space `X`, parameters be `theta` in a
parameter space `Theta`, recorded data be `y` in an observation space `Y`, and
a displayed representation be `v` in a display or embedding space `V`:

\[
x(t)\in X, \qquad \dot{x}=F(x;\theta),
\]

\[
y=H(x,\theta)+\epsilon, \qquad v=P(y).
\]

These equations are schematic: forcing/history can be part of the state or
additional inputs, and error need not be simply additive. `H` is the
observation operator and `P` is a projection, summary, coordinate
choice, or learned embedding. Both may be nonlinear, stochastic, many-to-one,
and scale-dependent. A visible neighborhood in `V` therefore need not be a
physical neighborhood in ordinary space or a dynamical neighborhood in `X`.

A probability distribution is not a substitute for its carrier space. It is a
measure over that space, for example `mu` on `X`, with density only after a
reference measure and coordinates are declared.

## Eight main themes

| Theme | Domain-native account | Why it matters |
|---|---|---|
| Carrier before shape | Every point belongs to a declared set or manifold; adjacency, dimension, and boundary are properties relative to it. | A closed loop can be a coastline, periodic orbit, energy contour, parameter boundary, or display artifact. |
| State versus location | A physical location says where something is; a Markov state contains enough information to determine evolution under the declared model, forcing, and closure. | Two states may occupy the same physical location but differ in velocity, temperature field, spin, forcing, or relevant history. |
| Configuration, phase, and function spaces | Many-body configurations require all positions; phase space adds conjugate momenta; continuum states are entire functions or fields. | A trajectory in phase space is not the spatial path of one parcel, and a point in function space can represent a whole ocean field. |
| Quantum state and representation | In the standard formulation, a pure quantum state is represented by a ray in Hilbert space (subject to the theory's sector structure); a position-space wavefunction, momentum representation, Bloch sphere, or Wigner function has its own rules. | An orbital lobe or quasi-probability contour is not a hard material shell or classical trajectory. |
| Parameter and control spaces | Coordinates are externally set or inferred parameters; regions encode model regimes, stability, fit, or outcomes. | A stability island or bifurcation boundary is not an island or wall in physical space. |
| Reciprocal and spectral spaces | Fourier wavenumber, frequency, eigenmode, and scale coordinates reorganize variation by oscillatory content. | A spectral peak locates power in scale/frequency, not an object at a geographic position. |
| Observation and data spaces | Sensor samples, catalog rows, images, retrieved fields, and summary statistics live after an operator maps the physical state to data. | Pixel adjacency and catalog distance depend on sampling, response, missingness, uncertainty, and preprocessing. |
| Projection and embedding | Maps into two or three display dimensions preserve selected relations and discard others. Learned embeddings add objectives, hyperparameters, initialization, and training data. | Clusters, gaps, global distances, density, and topology in a display may change without any change in the underlying system. |

## Space atlas

| Space | A point represents | Natural structure/evolution | Typical visual | Required declaration |
|---|---|---|---|---|
| Physical/base space `M` | a location or event | metric, geometry, material motion, fields over locations | map, section, volume, spacetime diagram | coordinates, frame, metric, time, boundaries |
| Configuration space `Q` | a complete arrangement of generalized coordinates | constraints and configuration paths | molecular configuration, mechanism geometry | degrees of freedom, constraints, symmetries |
| Phase/state space `X` or `T*Q` | a dynamically sufficient state, often `(q,p)` | flow/map, invariant sets, basins, separatrices | phase portrait, Poincare section, attractor | state variables, evolution law, time parameter |
| Field/function space `F` | one complete field `u(r)` | PDE flow on functions, norms, modes, attractors | mode coefficients, reduced coordinates | function class, domain, norm, boundary conditions |
| Hilbert/projective space `H` or `P(H)` | vector state or physical ray | unitary/open-system evolution, subspaces, observables | state coefficients, Bloch sphere, density matrix | inner product, basis, ray/normalization, operator |
| Reciprocal/spectral space `K` | wavenumber, frequency, eigenvalue, or modal coordinate | transform, dispersion, spectral transfer | spectrum, `k-omega` plot, eigenvalue plane | transform, window, normalization, conjugate variables |
| Parameter/control space `Theta` | a model, forcing, material property, or control setting | bifurcation sets, likelihood/posterior, sensitivity | regime map, response surface, posterior corner plot | parameter meaning, units, prior/range, fixed variables |
| Observation/data space `Y` | a possible record or feature vector | likelihood, error covariance, selection, missingness | image, catalog, profile, sensor vector | operator `H`, kernel, noise, resolution, selection |
| Display/embedding space `V` | a plotted or learned representation of data/state | projection objective and distortion | PCA/t-SNE/UMAP plot, color map, dashboard | map `P`, preserved relation, hyperparameters, stability |

### Probability is an overlay, not a location shortcut

Probability measures may live over physical positions, system states,
parameters, observations, or latent variables. These are different claims:

- material density over physical volume;
- ensemble density over phase space;
- quantum probability from a state and measurement;
- posterior density over parameters;
- sampling density in a data set.

Calling all five “density” does not make their units, normalization, evolution,
or ontology interchangeable.

## The space ledger

Every CONTOUR figure or comparison should record:

| Field | Required question |
|---|---|
| Carrier | In what set/manifold does each point live? |
| Point semantics | What complete entity does one point represent? |
| Coordinates and dimension | Which coordinates are shown, omitted, constrained, or redundant? |
| Metric/neighborhood | What makes two points near, and is that choice physically meaningful? |
| Dynamics | Does time generate a flow/map here, or is the diagram static? |
| Measure/density | Relative to what measure is occupancy or density defined? |
| Mapping in | Which state, observation, transform, or inference creates the representation? |
| Mapping out | Can the original state be reconstructed, and with what non-uniqueness? |
| Invariants | Which relations survive coordinate change or projection? |
| Loss/distortion | Which distances, topology, phase, sign, scale, or uncertainty were discarded? |

## Opening worked example — one ocean, eight spaces

| Representation | Carrier space | A point means | Pattern may mean | It does not mean automatically |
|---|---|---|---|---|
| latitude–longitude SST map | physical surface plus observation grid | retrieved temperature at a mapped cell/time | fronts, eddies, bands in a surface tracer | vertically coherent current or material barrier |
| latitude–depth section | physical cross-section | retrieved or sampled property at position/depth | layering, thermocline, overturning structure | full three-dimensional connectivity |
| temperature–salinity diagram | property/state projection | a sample or parcel property pair | water-mass classes and mixing lines | geographic adjacency or parcel trajectory |
| velocity phase portrait | reduced state space | values sufficient for the chosen reduced dynamics | fixed points, cycles, separatrices, basins | map location of a fluid body |
| complete gridded ocean state | field/function space | one whole multivariable field realization | ensemble trajectories, modes, attractors | one pixel or one parcel |
| `k-omega` spectrum | spectral space | power/amplitude at wavenumber and frequency | waves, dispersion branches, scale separation | where the wave is located |
| forcing/regime diagram | parameter space | one forcing/rotation/stratification setting | transitions among dynamical regimes | a boundary within the water |
| satellite image or learned embedding | observation/display space | pixel response or embedded record | sensor-visible organization or similarity | transparent access to the physical state |

The same ledger applies to Jupiter and Saturn: cloud-image latitude is physical
plus observational; pressure–latitude sections are retrieved physical sections;
wind–PV diagrams are diagnostic spaces; spectra are reciprocal spaces; and a
regime diagram in rotation, stratification, or forcing is parameter space.

## Representative cross-system examples

| Example | Native space | Useful structure | Transferable idea | Stopping point |
|---|---|---|---|---|
| River channel and floodplain | physical space | geometry, depth field, inundation boundary | physical adjacency and topographic constraint | hazard threshold is not parcel history |
| Ocean temperature–salinity plot | property projection | mixing relations and water-mass classification | lower-dimensional diagnostic coordinates | diagram distance is not geographic distance |
| Jovian `k-omega` spectrum | spectral space | wave branches and characteristic scales | transform-domain selection | spectral resemblance alone does not identify mechanism |
| Pendulum phase portrait | phase space | fixed points, periodic orbits, separatrix | invariant dynamical geometry | loop is not the bob's spatial path |
| Orbital resonance map | action-angle/phase space | libration islands and chaotic layers | Hamiltonian structures | island is not a radial shell |
| Atomic orbital image | configuration/physical representation of a quantum state | equal probability-density surfaces and nodes | operator-selected state structure | lobe is not an electron body or trajectory |
| Bifurcation diagram | parameter × state-summary space | branches, onset, hysteresis | regime selection under control change | branch separation is not spatial distance |
| t-SNE/UMAP science plot | learned display space | algorithm-selected local neighborhoods | exploratory representation | cluster area, density, gap, and global distance are not automatically faithful |

## Prohibited substitutions — acceptance-gate test

| Tempting substitution | Test | Result |
|---|---|---|
| physical contour = material boundary | Does it advect with the same parcels over a declared interval? | **Prohibited unless tested.** |
| phase-space loop = path in ordinary space | Does each plotted axis denote physical position? | **Prohibited; usually false.** |
| parameter-space island = bounded physical object | Do axes denote spatial coordinates and a physical metric? | **Prohibited.** |
| probability density = material density | Do measure, units, normalization, and evolution law match? | **Prohibited unless explicitly mapped.** |
| quantum orbital = classical orbit | Does the representation specify a trajectory with simultaneous classical position and momentum? | **Prohibited.** |
| spectral peak = localized object | Is phase retained and an inverse localization demonstrated? | **Prohibited unless reconstructed.** |
| image adjacency = physical adjacency | Is the projection/kernel locally one-to-one at the stated resolution? | **Prohibited unless established.** |
| embedding cluster = natural discrete class | Is it stable across objectives, hyperparameters, seeds, sampling, and a conventional baseline? | **Prohibited unless validated.** |
| topological feature in a projection = topology of source space | Is the map a homeomorphism onto its image on the relevant set? | **Prohibited unless proved or tested.** |
| shared Hilbert-space form = shared quantum physics | Do observables, commutators, state interpretation, dynamics, and measurement rules map? | **Prohibited.** Classical Koopman descriptions are a direct counterexample. |

The C02 registry gate passes when these substitutions are actively rejected,
not merely when the spaces receive names.

## Coordinate and mapping discipline

Coordinate changes within one space and maps between different spaces are not
the same operation. A legitimate comparison must distinguish:

1. **relabeling:** an invertible coordinate change on the same object;
2. **projection/marginalization:** a many-to-one map that loses information;
3. **transform:** a representation change whose inverse may exist only with
   phase, basis, boundary, or sampling information;
4. **reconstruction:** inference of a state space from observations under
   explicit conditions;
5. **embedding:** placement into a new space designed to preserve selected
   relations rather than all relations;
6. **coarse-graining:** intentional equivalence of many microstates under a
   macro-description.

Statements about distance, connectivity, density, or topology must name which
of these operations occurred.

## Counterexamples that set the boundary

1. A pendulum's closed phase-space orbit is not the circular arc traced by its
   bob.
2. Two ocean samples can be neighbors in temperature–salinity space while
   lying thousands of kilometers apart.
3. Fourier magnitude can show the same spectral peak for signals with very
   different spatial localization when phase is discarded.
4. A Wigner function may take negative values, so it is not an ordinary joint
   probability density over classical position and momentum.
5. A classical system can be represented with Hilbert-space operators through
   Koopman methods without thereby becoming quantum.
6. t-SNE/UMAP displays can change cluster sizes, gaps, and global distances as
   objectives and hyperparameters change.
7. Delay-coordinate reconstruction can recover a state-space image only under
   assumptions; an arbitrary sensor trace is not automatically the attractor.

## Research queue

### Explanatory questions

1. Build one animated example that moves from a pendulum in physical space to
   its phase portrait, spectrum, parameter diagram, and sensor record.
2. Show one ocean field in map, section, property, spectral, state, parameter,
   and observation spaces with the same data lineage.
3. Explain why a point can mean a location, a whole configuration, an entire
   field, a parameter choice, or one record.

### Cross-system comparison questions

1. Which relations—order, metric, topology, probability, invariance, or
   dynamics—are actually preserved by each proposed cross-system map?
2. When can a classical phase-space density and quantum quasi-distribution
   support the same calculation without sharing interpretation?
3. Which river–lake–ocean–gas-giant comparisons survive compatible physical
   coordinates but fail after observation kernels differ?

### Candidate later validations

- Perturb projection, metric, preprocessing, embedding hyperparameters, and
  random seed; score stability of apparent clusters and gaps.
- Retain versus discard Fourier phase and measure localization loss.
- Forward-model one physical field through two sensors and compare whether
  neighborhood, topology, and boundary claims survive.
- Test a delay-coordinate reconstruction against known simulated state space
  while varying observable, lag, noise, and sampling cadence.

### Deliberately deferred

- declaring a universal metric across spaces;
- treating visualization embeddings as generative physical models;
- equating classical and quantum Hilbert-space formulations;
- selecting a cross-system mechanism before C03–C05 are surveyed;
- reopening the parked Sicily experiment.

## Literature basis

The standard-depth source map is
[`../signals/discover/literature/c02-spaces-patterns-inhabit-literature-2026-08-14.md`](../signals/discover/literature/c02-spaces-patterns-inhabit-literature-2026-08-14.md).

## Orientation decision

Retain C02 at `concept-ready`; governance forbids automatic demotion of an
existing later state. This pass backfills the breadth gate and passes the
registry acceptance test by explicitly rejecting ten prohibited substitutions.
The standard review is recorded in
[`../signals/roles/check/c02-spaces-patterns-inhabit-roles-check-2026-08-14.md`](../signals/roles/check/c02-spaces-patterns-inhabit-roles-check-2026-08-14.md).
All P2 findings are resolved while the L2 ceiling remains in force. This does
not validate a universal metric, a faithful embedding, or a shared mechanism.
