# ROOT-50 Plan: Negative Pell Table Script

Status: draft-started
Claim stage: reproducibility scaffold

## Key Question

How can ROOT regenerate the ROOT-49 negative Pell table without relying on an
untracked terminal command?

## Working Claim

A small standard-library script can compute the square-root continued-fraction
periods for nonsquare `D = 2..30`, produce the Markdown rows, and check them
against the ROOT-49 table.

## Method

1. Add `scripts/negative-pell-table.py`.
2. Generate nonsquare `D = 2..30` rows.
3. Compute continued-fraction period blocks.
4. Detect odd-period negative Pell seeds.
5. Add a `--check` mode that validates rows against ROOT-49.

## Deliverable

A script, draft note, findings file, source ledger, role review, figure plan,
and SVG showing the reproducibility loop.

## Role Gates

- Mathematical Custodian: verify recurrence, period closure, and witness checks.
- Source Steward: keep theorem proof separate from computation.
- Visual Editor: show script-to-table reproducibility.
- Boundary Keeper: prevent computation output from becoming proof by itself.

## Cross-Paper Interfaces

- Supports ROOT-49's verified `D` table.
- Supports ROOT-48's theorem scaffold with reproducible sample evidence.
