# Methods

CONTOUR methods begin with standard domain physics and make cross-system
translation explicit. Planned method families include dimensional regime
comparison, state-space/operator mapping, observation models, multiplicity-aware
nulls, held-out scoring, survival/hazard analysis, and replayable provenance.

## Required control artifacts

- [`module-contract-template.md`](module-contract-template.md) binds claims,
  physics, selector interactions, dimensions, observation, inference,
  literature, custody, and publication.
- [`literature-map-template.md`](literature-map-template.md) records the
  foundational/recent/contrary/methodological lineage.
- [`chapter-claim-register-template.csv`](chapter-claim-register-template.csv)
  keeps public prose at the evidence level earned by its owning module.

### C03 versus M03

C03 specifies how a physical state becomes data: `y = H(x) + noise`, including
resolution, cadence, kernels, missingness, fitting, and thresholds. M03 performs
inference through that specified operator and tests how conclusions change
under compatible alternate operators. A case cannot substitute one for the
other.
