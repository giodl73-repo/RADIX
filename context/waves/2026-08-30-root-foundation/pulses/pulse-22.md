# Pulse 22: ROOT-15 bond order test

## Goal

Start `ROOT-15: Bond Order as a Counting Test`, turning ROOT-14's LCAO bridge
into a small molecule table that separates orbital occupancy, bond order,
magnetism, and measured chemistry.

## Changes

- Add ROOT-15 paper plan.
- Add source cluster for introductory MO bond order and O2 paramagnetism.
- Add findings, working draft, figure plan, and SVG figure.
- Add role review through the ROOT panel.
- Add `.roles/README.md` as the missing role-panel entry point.
- Mark ROOT-15 as `draft-started` in the research program.

## Boundary

ROOT-15 uses bond order as model bookkeeping, not as bond energy. It may cite
O2 paramagnetism as an MO evidence case, but it does not attempt quantitative
spectroscopy, computational chemistry, or a universal bond-strength formula.

## Validation

- `git diff --check`
- SVG XML parse for `figures/bond-order-counting-test.svg`
- risky-term scan for exactness, energy, magnetism, and unsupported language
