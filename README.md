# CONTOUR

**How continuous dynamics select persistent structure.**

CONTOUR studies how systems with continuous states, fields, or evolution
generate persistent bands, shells, gaps, islands, barriers, and transitions
across scales. Its first cases compare ocean and gas-giant fluids, then atomic
states and planetary orbital structure. Discrete spectra and genuinely discrete
models remain part of the comparison rather than exceptions hidden by the
tagline.

The repository does not assume that similar pictures share a mechanism.
Resonance is one structure selector alongside spectra, boundaries,
instabilities, topology, turbulent transport, and metastability.

## Comparison contract

Every case identifies:

1. the state space in which the pattern lives;
2. governing variables, equations, units, and boundaries;
3. the process selecting persistent structure;
4. the mechanism and rate of transitions;
5. the observation operator mapping physical state to data; and
6. a held-out consequence distinguishing the model from fair alternatives.

## Evidence ladder

| Level | Claim | Required evidence |
|---|---|---|
| L1 | visual resemblance | defined features and reproducible comparison |
| L2 | shared mathematical structure | explicit variables, equations, limits, and mapping |
| L3 | predictive model | frozen parameters, held-out data, nulls, and scoring rule |
| L4 | shared causal architecture | dimensioned dynamics, rates, conservation laws, and failures |
| L5 | same physics across scales | all earlier gates plus a scale bridge and novel confirmation |

Evidence never advances automatically from one level to the next.

## Initial cases

- `cases/ocean-gas-giants/` — rotating-fluid regimes, jets, vortices, transport
  barriers, heat storage, boundaries, and observation kernels.
- `cases/atomic-orbital-architecture/` — quantum states, classical resonance
  islands, shell proposals, metastable escape, and catalog selection.

IT³ is one externally claimed model audited inside the second case. It does not
define CONTOUR and is not treated as validated physics.

## Repository map

| Path | Purpose |
|---|---|
| `concepts/` | reusable distinctions and evidence ladders |
| `methods/` | comparison, null, provenance, and observation contracts |
| `cases/` | domain-specific research programs and evidence |
| `.roles/` | adversarial scientific, editorial, and stakeholder review |
| `reviews/` | role-review findings and fixed-point records |
| `context/waves/` | TRACKER-style execution history |
| `provenance/` | source commits, migration decisions, hashes, and licenses |

Program responsibility, lifecycle states, pause rules, and terminal negative
outcomes are defined in [governance](GOVERNANCE.md).

## Program navigation

- [Research program](PROGRAM.md) — six-part architecture, 39 modules, flagship
  questions, module contract, and sequencing
- [Module registry](MODULE-REGISTRY.csv) — authoritative priority,
  dependencies, state, and acceptance gates
- [Story and table of contents](STORY-TOC.md) — five-act, 20-chapter reader
  journey and visual sequence
- [Controlled vocabulary](GLOSSARY.md) — operational bridge terms and required
  domain qualifications
- [Governance](GOVERNANCE.md) — artifact owners, lifecycle states, pause, and
  deprecation rules
- [RESONANCE asset map](ASSET-MAP.md) — migrate/adapt/reference/exclude decisions
  after the program architecture was frozen
- [Product plan](PRODUCT_PLAN.md) — delivery waves, quality gates, and non-goals

## Status

Foundation wave. Private GitHub remote established; no public publication,
empirical promotion, or claim of cross-scale physical identity.

## Validation

```powershell
pwsh -File tools/validate-repo.ps1
git diff --check
```

## Relationship to RESONANCE

CONTOUR originated from research conducted in RESONANCE and reuses proven
operating practices: evidence ceilings, preregistration, source custody,
continuity, role review, and explicit nonclaims. It is scientifically
independent: no RMM variable or formula is required to state, run, or falsify a
CONTOUR case.

## License

CONTOUR uses separate licenses for software and content. Source code,
executable scripts, tests, configuration, and ordinary software
documentation are MIT-licensed (copyright Gio Della-Libera). Original
non-software content is licensed CC BY-NC 4.0 (copyright Gio Della-Libera);
commercial use of that content requires separate written permission.
Third-party material remains under its own terms.
See [LICENSE](./LICENSE) for the complete notice.
