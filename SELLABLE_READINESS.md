# ROOT Sellable Readiness

Status: minimum buyer-call packet ready
Scope: private prospect validation, not public launch

## Decision

ROOT has reached a sellable position for a first buyer conversation.

The sellable offer is `ROOT Visual Geometry Briefs`: private proof-first visual
geometry packets for educators, designers, writers, and enrichment programs.

The first demonstrable packet is `Roots, Phi, and Form`, with a three-module
sample covering:

1. `sqrt(2)` as the square diagonal;
2. `sqrt(3)` as the cube diagonal;
3. `sqrt(5)` inside phi.

## Evidence Checklist

| Requirement | Evidence | Status |
|---|---|---|
| Buyer-facing offer is named. | `SELLABLE_POSITION.md`; `docs/sellable/buyer-one-pager.md`. | pass |
| Buyer audience is defined. | `SELLABLE_POSITION.md`; `PRODUCT_PLAN.md`. | pass |
| Packet outline exists. | `docs/sellable/packet-spec.md`. | pass |
| At least three sample modules exist. | `docs/sellable/samples/root-01-square-diagonal-sample.md`; `root-02-cube-diagonal-sample.md`; `root-03-root-inside-phi-sample.md`. | pass |
| Rendered sample artifact exists. | `output/pdf/root-visual-geometry-sample-packet.pdf`. | pass |
| Offer sheet exists. | `docs/sellable/offer-sheet.md`; `output/pdf/root-offer-sheet.pdf`. | pass |
| Source and attribution posture exists. | `docs/sellable/attribution-notes.md`; paper-local `sources.md` files. | pass |
| Commercial rights boundary exists. | `LICENSE.md`; `docs/sellable/attribution-notes.md`; PDF boundary note. | pass |
| Buyer-call path exists. | `docs/sellable/buyer-call-script.md`. | pass |
| Prospect outreach exists. | `docs/sellable/prospect-outreach.md`. | pass |
| Scoped offer template exists. | `docs/sellable/scoped-offer-template.md`. | pass |
| Prospect evidence capture exists. | `docs/sellable/prospect-pipeline.md`; `docs/sellable/objection-log.md`. | pass |
| Close and delivery templates exist. | `docs/sellable/statement-of-work-template.md`; `docs/sellable/payment-checklist.md`; `docs/sellable/delivery-record-template.md`. | pass |
| Safety boundaries are explicit. | `README.md`; `SELLABLE_POSITION.md`; packet sample claim tables. | pass |

## What Can Be Sold Now

Sell a scoped private engagement:

- a starter visual geometry brief;
- a 60-90 minute workshop built from the packet;
- a custom brief on roots, phi, proportion, or bounded natural-form claims;
- commercial diagram/text licensing for original ROOT material.

Do not sell this as a public course, textbook replacement, medical/nature
explanation, or chemistry simulation product.

First-sales kit:

- sample packet: `output/pdf/root-visual-geometry-sample-packet.pdf`;
- offer sheet: `output/pdf/root-offer-sheet.pdf`;
- outreach copy: `docs/sellable/prospect-outreach.md`;
- call script: `docs/sellable/buyer-call-script.md`;
- scoped offer: `docs/sellable/scoped-offer-template.md`.
- prospect ledger: `docs/sellable/prospect-pipeline.md`;
- objection log: `docs/sellable/objection-log.md`.
- SOW template: `docs/sellable/statement-of-work-template.md`;
- payment checklist: `docs/sellable/payment-checklist.md`;
- delivery record: `docs/sellable/delivery-record-template.md`.

## Proof of Current Packet

Generated artifact:

```text
output/pdf/root-visual-geometry-sample-packet.pdf
```

Build command:

```powershell
python scripts/build-visual-geometry-sample-packet.py
```

Validation:

- generated PDF has 3 pages;
- page text contains all three sample module titles;
- rendered pages were visually inspected for clipping, overlap, hierarchy, and
  diagram labels;
- `git diff --check` passed.

## Remaining Before Public Launch

Public launch still requires:

1. final bibliography format;
2. full five-module packet if using the complete `Roots, Phi, and Form` outline;
3. final review of phyllotaxis/natural-form claims;
4. portfolio approval to make any repo or artifact public.
