# Pulse 41: Non-Rectangle Companion Packet

Status: complete

## Aim

Give non-rectangle prime roots a visual companion packet using `sqrt(11)` and
`sqrt(19)`.

## Changes

- Add ROOT-26 plan, draft, findings, sources, figure plan, and role review.
- Add an SVG diagram showing two mean-proportional construction rows.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `sqrt(11)`, `sqrt(19)`, `AC = 1`, `CB = 11`, `CB = 19`,
  and `CD^2 = AC * CB`.
- Confirm no decimal approximation appears.
- Run `git diff --check`.

## Outcome

ROOT now has paired visual packets for the prime-root atlas: rectangle-positive
rows for `sqrt(13)` and `sqrt(17)`, and non-rectangle mean-proportional rows
for `sqrt(11)` and `sqrt(19)`.
