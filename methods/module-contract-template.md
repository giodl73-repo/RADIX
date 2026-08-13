# Module Contract Template

Copy this template when opening a research module. A module cannot advance from
`planned` until every field has a value or an explicit `not applicable` reason.

## Identity and responsibility

- Module ID and title:
- Registry state:
- Owning role/steward:
- Dependent modules and public chapters:
- Last validation commit:

## Question and evidence

- Falsifiable claim:
- Current L1–L5 level and ceiling:
- Result classes allowed: positive / partial / incompatible / negative /
  unresolved
- Conventional baseline:
- Flexible null reproducing search choices:
- Held-out or prospective consequence:
- Frozen score, acceptance threshold, and stopping rule:

## Physical contract

- Domain-native state and state space:
- Governing equations or operator:
- Initial and boundary conditions:
- Control parameters:

| Quantity | Symbol | Dimensions | Units | Uncertainty/ensemble | Measurement or derivation |
|---|---|---|---|---|---|
| | | | | | |

| Dimensionless group | Definition | Regime represented | Measurability | Comparison stop condition |
|---|---|---|---|---|
| | | | | |

## Selection and transition

| Function | Domain-native selector/process | Diagnostic | Distinguishing perturbation |
|---|---|---|---|
| sets available states | | | |
| chooses among states | | | |
| maintains persistence | | | |
| changes visibility only | | | |

- Transition states and pathways:
- Rate/hazard/frequency, units, ensemble, and observation window:
- Coordinate or representation sensitivity:
- Counterexample with the same visual signature:

## Observation contract

Use C03 to specify the forward operator and M03 to infer through it.

- Physical state `x`:
- Forward operator `H` and recorded data `y = H(x) + noise`:
- Direct measurements:
- Fitted, interpolated, thresholded, or derived products:
- Resolution, cadence, kernel, missingness, and detection limits:
- Alternate compatible operators:
- Stability result across operators:

## Transfer and literature

- Explicit variable/equation/coefficient/boundary/operator bridge:
- Breakdown boundary and negative-transfer result:
- Literature map: [`literature-map-template.md`](literature-map-template.md)
- Vocabulary introduced or departed from:

## Custody, validation, and publication

- Asset manifest:
- Reproduction command and environment:
- Required role reviews:
- Dimensional/consistency checks:
- Claim-register rows:
- Open P3 owner and phase:

## Exit decision

- Acceptance gate result:
- Next registry state or reason to pause:
- What was learned if the result was negative or incompatible:
