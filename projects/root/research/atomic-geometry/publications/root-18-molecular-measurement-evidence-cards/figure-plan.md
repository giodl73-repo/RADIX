# ROOT-18 Figure Plan

## Figure 1: Molecular measurement evidence gate

Path:
`research/atomic-geometry/publications/root-18-molecular-measurement-evidence-cards/figures/molecular-measurement-gate.svg`

Purpose:

- show how a model count becomes a measured claim only through a source card;
- prevent measured values from entering publication tables without context;
- make draft, conditional, and publication-ready states visible.

Constraints:

- do not show molecule geometry;
- use workflow boxes only;
- label the gate as source custody, not proof of the model;
- keep automation deferred.

Validation:

- parse SVG as XML;
- confirm labels `model count`, `source card`, `allowed claim`, and
  `publication table`;
- confirm no scraping or automation claim is present.
