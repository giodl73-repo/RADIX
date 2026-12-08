# ROOT-58 Plan: Least-Unit Reverse Route

Status: draft-started
Claim stage: proof-route scaffold

## Key Question

If Stark remains inaccessible, what internal proof route could show that a
negative Pell solution forces odd continued-fraction period?

## Working Claim

The promising internal route is to choose the least positive negative-norm unit,
prove it is a continued-fraction convergent, then prove it aligns with a period
endpoint whose norm sign is `(-1)^L`.

## Method

1. State the reverse-direction target.
2. Introduce the least positive negative-norm unit.
3. Derive the approximation pressure from the norm equation.
4. List the missing continued-fraction lemmas.
5. Keep the route proof-gated until those lemmas are established.

## Deliverable

A least-unit route note, draft, findings file, sources file, figure plan, role
review, and SVG diagram for the reverse-direction proof strategy.

## Role Gates

- Mathematical Custodian: verify the route does not skip the convergent and
  endpoint-placement lemmas.
- Source Steward: keep source targets visible.
- Boundary Keeper: prevent route status from becoming theorem status.
- Visual Editor: make the least-unit chain readable.

## Cross-Paper Interfaces

- Extends ROOT-56's proof ledger.
- Extends ROOT-57's Stark audit fallback path.
- Uses ROOT-51 and ROOT-52 for convergent/norm context.
