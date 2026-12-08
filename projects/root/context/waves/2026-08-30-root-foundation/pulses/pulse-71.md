# Pulse 71: Negative Pell Proof Ledger

Status: complete

## Aim

Deepen the negative Pell theorem route by separating the local endpoint
derivation from the externally gated reverse theorem.

## Changes

- Add ROOT-56 plan, draft, findings, sources, figure plan, and role review.
- Add a negative-Pell proof-ledger SVG.
- Add `docs/research/negative-pell-proof-appendix-ledger.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `proof ledger`, `Q_L = 1`, `endpoint sign`,
  `odd period seed`, `reverse gate`, and `Stark target`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a sharper proof-appendix ledger: odd-period seed production follows
from the endpoint identity once `Q_L = 1` is sourced, while the reverse
direction remains the named theorem gate.
