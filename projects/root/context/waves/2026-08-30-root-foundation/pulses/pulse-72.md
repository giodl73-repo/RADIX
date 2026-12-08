# Pulse 72: Stark Source Audit

Status: complete

## Aim

Audit whether Stark's Theorem 7.26 can be promoted from citation target to
checked source for the negative Pell reverse direction.

## Changes

- Add ROOT-57 plan, draft, findings, sources, figure plan, and role review.
- Add a Stark source-audit SVG.
- Add `docs/research/negative-pell-stark-source-audit.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `Stark audit`, `citation trail`, `Gawron-Kobos`,
  `Fouvry-Kluners`, `Ikenaga`, and `direct text gate`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now distinguishes a credible Stark citation trail from direct theorem-text
verification. The reverse direction remains source-gated.
