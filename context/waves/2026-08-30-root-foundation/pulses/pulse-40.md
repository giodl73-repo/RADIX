# Pulse 40: Prime Rectangle Visual Packet

Status: complete

## Aim

Turn the rectangle-positive side of the prime-root atlas into a visible packet
using `sqrt(13)` and `sqrt(17)`.

## Changes

- Add ROOT-25 plan, draft, findings, sources, figure plan, and role review.
- Add an SVG diagram showing `sqrt(13)` from `2^2 + 3^2` and `sqrt(17)` from
  `1^2 + 4^2`.
- Update program and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `sqrt(13)`, `sqrt(17)`, `2^2 + 3^2 = 13`, and
  `1^2 + 4^2 = 17`.
- Confirm no decimal approximation appears.
- Run `git diff --check`.

## Outcome

ROOT now has both sides of the prime-root representation story in visual form:
integer-rectangle diagonals for selected `1 mod 4` primes and the
mean-proportional route for non-rectangle prime roots.
