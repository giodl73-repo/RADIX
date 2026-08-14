# C01 — Contours and Level Sets

**Registry state:** `survey-ready`

**Traversal state:** orientation and standard role review complete

**Evidence ceiling:** L2 mathematical and interpretive framework. A contour can
describe a measured or modeled field without proving a material boundary or a
mechanism.

## Plain-language question

When we draw a line around something in a fluid, planet, phase portrait, atomic
image, or data map, what exactly is equal on that line—and what does the line
actually tell us exists?

## Scope

C01 defines contours, level sets, sublevel/superlevel regions, fronts, edges,
and thresholded objects. It asks what variable is plotted, where that variable
lives, which value was chosen, how time enters, and how measurements became a
field.

It does not decide whether a feature is dynamically coherent, topologically
protected, resonant, or mechanistically shared. Those are later selector,
observation, and inference questions.

## Conventional mathematical baseline

For a scalar field

\[
q : D \rightarrow \mathbb{R},
\]

defined on a domain or state space `D`, the level set at value `c` is

\[
L_c(q)=\{x\in D:q(x)=c\}.
\]

In two dimensions this is usually a contour line; in three dimensions it is an
isosurface. The associated regions are

\[
S_c^- = \{x:q(x)<c\}, \qquad S_c^+ = \{x:q(x)>c\}.
\]

This definition says nothing yet about matter, permanence, transport, or
causality. It states only that a named scalar takes a selected value in a named
space.

![Anatomy of a contour: field, level, line, regions, and observation](figures/figure-c01-anatomy-of-contour.svg)

## Eight main themes

| Theme | Domain-native account | Why it matters |
|---|---|---|
| Field before line | A contour belongs to a scalar field `q` over a domain `D`; the line has no meaning without both. | The same curve can be an isotherm, height contour, probability isosurface, or image-brightness threshold. |
| Level and inequality | `q=c` defines a boundary; `q<c` and `q>c` define regions. Choosing `c` is a scientific or display decision. | Moving the level can grow, shrink, merge, split, create, or erase apparent objects. |
| Scalars derived from richer states | Velocity, stress, and other states are vector or tensor fields. Contouring requires a chosen scalar such as speed, vorticity, pressure, strain, `Q`, or `lambda_2`. | Different diagnostics can yield different “objects” from the same flow. |
| Gradient and finite width | A contour is geometrically thin, but a physical transition usually has width. A front is commonly associated with a large gradient, not merely one selected level. | It separates mathematical lines from finite transition zones and material interfaces. |
| Topology across levels | Connected components and holes change when a level passes critical values of the field. Contour trees and persistence summarize this evolution. | One attractive level can hide how unstable the apparent object is to threshold choice. |
| Eulerian versus material boundary | An instantaneous contour is fixed in a chosen coordinate description at one time. A material boundary must move with the fluid and inhibit exchange over time. | Closed height, temperature, vorticity, or color contours do not automatically trap the same parcels. |
| Discrete extraction and uncertainty | Real contours are computed from sampled pixels, voxels, tracks, grids, or interpolants. Resolution, noise, interpolation, ambiguity rules, and thresholding affect position and connectivity. | A plotted contour is an algorithmic product, not a transparent trace supplied by nature. |
| Observation and representation | Schematically, the recorded data are `y=H(x)+epsilon`, not necessarily the physical state `x`. The operator `H` may be nonlinear or stochastic and can include retrieval, projection, averaging, filtering, interpolation, and display. | A cloud edge, SST band, altimetric contour, and direct velocity boundary require different interpretations. |

## Contour anatomy card

Every contour used by CONTOUR must answer these fields before interpretation:

| Field | Required question |
|---|---|
| Domain `D` | Does the pattern live in physical, phase, parameter, configuration, or observation space? |
| Scalar `q` | What exact quantity is equal—temperature, density, height, speed, vorticity, pressure, probability density, brightness, or something else? |
| Level `c` | Why this value, and was it chosen before or after seeing the shape? |
| Inequality orientation | Which side is `q<c` and which is `q>c`? |
| Units and coordinate | What are the units, vertical coordinate, frame, projection, and time? |
| Gradient/width | How rapidly does `q` change across the contour, and what is the physical transition width? |
| Topology | Does the component persist under nearby levels, resolutions, and interpolants? |
| Materiality | Does the boundary move with parcels or only describe an instantaneous field? |
| Observation operator `H` | Which sensor, retrieval, interpolation, filter, and threshold produced the field? |
| Uncertainty | How uncertain is the contour position, existence, and connectivity? |

For small scalar error `delta q` away from a critical point, the local normal
position error is approximately

\[
\delta n \approx \frac{\delta q}{|\nabla q|}.
\]

The units are length because `delta q` is divided by change in `q` per length.
Weak gradients make a contour position fragile; near `|grad q|=0`, the linear
estimate breaks down and topology may change. This is a first-order local
approximation, not a complete uncertainty model.

## Opening worked example — six descriptions inside one ocean

| A01 description | Is it itself a contour? | Correct C01 treatment | Common mistake |
|---|---|---|---|
| Water mass | usually no | a multivariate property/history class may be approximated by volumes bounded by several temperature, salinity, or density surfaces | treating one isotherm as the complete edge of an immutable water body |
| Current | no | a vector velocity/transport field; contour a declared scalar diagnostic only when useful | drawing a speed contour and calling it the material boundary of the current |
| Front | not necessarily | a finite zone of strong scalar gradient and shear; a central contour may locate it approximately | equating the zero-width contour with the full physical transition |
| Eddy or vortex | not by definition | a coherent flow feature tested through a declared vortex/coherence diagnostic; closed contours are method-dependent candidates | assuming any closed SSH, pressure, or vorticity contour traps water |
| Wave | a phase contour can describe one aspect | equal-phase, displacement, pressure, or height contours move through the medium according to a dispersion relation | interpreting crest motion as bulk parcel transport |
| Tracer band | it can be thresholded into contours | an observation-space pattern whose relationship to velocity, material transport, and depth must be tested | promoting a color or SST boundary directly to a dynamical jet |

## Cross-system example atlas

| Example | Domain `D` | Scalar `q` | Level or feature | What it can establish | What it cannot establish alone |
|---|---|---|---|---|---|
| Topographic map | geographic surface | elevation | chosen height | equal-elevation locus and regions above/below | a wall, watershed, or transport barrier without additional geometry |
| River inundation map | land surface | water depth or surface elevation | zero depth or hazard threshold | modeled wet/dry or risk extent | observed parcel history or exact flood edge under uncertainty |
| Lake thermocline plot | basin cross-section | temperature, density, or gradient magnitude | isotherm/isopycnal or gradient ridge | layer geometry and transition position | one permanently material boundary |
| Ocean front | ocean surface or volume | temperature, salinity, density, buoyancy, or gradient magnitude | chosen contour or front ridge | sharp property transition at a stated scale | a unique water-mass boundary or transport barrier |
| Ocean eddy from altimetry | mapped ocean surface | sea-surface-height anomaly | closed contour around an extremum | an operator-dependent eddy candidate and track | direct subsurface velocity or guaranteed material trapping |
| Jovian belt/zone edge | latitude–longitude–pressure or image plane | radiance, temperature, aerosol opacity, chemistry, or wind diagnostic | brightness/thermal threshold or gradient | boundary in the selected retrieved or observed variable | one vertically aligned material boundary or current |
| Saturn hexagon | image/pressure level | brightness, temperature, or wind-derived quantity | wave/jet edge contour | geometry and time evolution of the observed pattern | mechanism, depth, or materiality from shape alone |
| Orbital resonance map | classical phase space | Hamiltonian, resonant angle behavior, or stability diagnostic | energy contour/separatrix | phase-space regimes under the specified model | a physical shell in ordinary space |
| Atomic isodensity surface | configuration/physical coordinate representation | probability density `|psi|^2` or electron density | chosen density | surface of equal plotted density | electron trajectory or hard atomic boundary |
| Parameter/bifurcation map | parameter space | outcome, stability, or likelihood scalar | threshold/category boundary | regimes of a model or inference pipeline | a material boundary in the modeled system |

These examples share a representation grammar, not automatically a governing
equation or dynamical regime. Geometry, rotation, stratification,
compressibility, forcing, boundaries, and damping must be supplied separately
before a fluid-to-fluid mechanism transfer is attempted.

## Terminology map

| Term | Operational meaning | Relationship | Main caution |
|---|---|---|---|
| contour / isoline | connected portion of `q=c` in two dimensions | same mathematical family | may have multiple components and depends on the chosen scalar/level |
| isosurface | `q=c` in three dimensions | higher-dimensional analogue | extraction and topology depend on sampling and interpolation |
| level set | all points where a function has one value | general mathematical object | “level-set method” can also mean an evolution algorithm, not merely a plotted contour |
| edge | image or signal location selected by a detection operator | sometimes near a physical gradient | detection/localization tradeoffs and filtering matter |
| front | finite physical transition zone, often with strong gradient and shear | may be represented by a contour or ridge | not intrinsically zero width or material |
| interface | boundary between phases/materials or modeled regions | sometimes a material level set | its physics must specify jump conditions and motion |
| boundary | limit of a set or physical domain | broad functional term | can be solid, material, diagnostic, probabilistic, or display-only |
| separatrix | invariant boundary separating trajectory regimes in a dynamical model | stronger than a generic contour | lives in state/phase space and requires dynamical invariance |
| barrier | structure inhibiting transport | possible dynamical consequence | a closed contour is not enough; permeability and time interval matter |
| object | connected region returned by a definition/algorithm | useful bookkeeping label | assignment does not prove natural discreteness or mechanism |

## Counterexamples that set the boundary

1. A closed contour around a hill is not a wall.
2. A closed sea-surface-height contour can identify an eddy candidate without
   guaranteeing that the same water remains inside it.
3. A temperature front can cross a current, move relative to parcels, or be
   sharpened by the observation/filtering pipeline.
4. A vorticity contour can include strong shear that is not a coherent vortex.
5. Two contour algorithms can connect the same sampled cell differently unless
   ambiguity rules are fixed.
6. A probability-density isosurface has no uniquely natural threshold and is
   not a hard edge of an atom.

Topological persistence across nearby scalar levels or bounded perturbations is
also not persistence through physical time. The latter requires an evolution
law, trajectories, and a declared time interval.

## Research queue

### Explanatory questions

1. Build a visual sequence showing one scalar field at several levels and the
   resulting component merges/splits.
2. Show one velocity field contoured by speed, vorticity, pressure, and a vortex
   diagnostic to demonstrate diagnostic dependence.
3. Animate Eulerian contour motion versus material-particle transport.

### Cross-system comparison questions

1. Which contour attributes—gradient, curvature, topology, persistence, or
   transport permeability—remain meaningful across observation systems?
2. How should multivariate water-mass and planetary belt classifications be
   compared when neither is a single scalar level set?
3. Which visual boundary terms are true mathematical equivalents and which are
   only analogous roles?

### Candidate later validations

- Perturb level, resolution, interpolation, filter, and sensor kernel for one
  ocean and one planetary field; measure positional and topological stability.
- Test whether candidate closed contours materially retain tracers better than
  matched geometric null contours.
- Compare several vortex diagnostics on one frozen vector field and report
  agreement, disagreement, and frame dependence.

### Deliberately deferred

- selecting one universal contour level or vortex diagnostic;
- treating topological persistence as physical persistence without a time and
  transport model;
- claiming that visual contour agreement establishes shared mechanism;
- reopening the parked Sicily experiment.

## Literature basis

The standard-depth source map is
[`../signals/discover/literature/c01-contours-level-sets-literature-2026-08-13.md`](../signals/discover/literature/c01-contours-level-sets-literature-2026-08-13.md).

## Orientation decision

Promote C01 from `planned` to `survey-ready`. The orientation satisfies the
registry gate by requiring a named variable, level, space, and observation
operator. The standard role review is recorded in
[`../signals/roles/check/c01-contours-level-sets-roles-check-2026-08-13.md`](../signals/roles/check/c01-contours-level-sets-roles-check-2026-08-13.md).
It resolves all P2 findings while retaining an L2 ceiling. This promotion does
not validate a universal contour diagnostic or reopen the parked Sicily
experiment.
