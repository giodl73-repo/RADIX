# Pulse 48: Wilson Theorem Proof

Status: complete

## Aim

Close the Wilson theorem dependency left open by ROOT-31 and ROOT-32.

## Changes

- Add ROOT-33 plan, draft, findings, sources, figure plan, and role review.
- Add a Wilson inverse-pairing SVG.
- Update ROOT-31 and ROOT-32 source posture.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `inverse pairs`, `1`, `-1`, `(p - 1)! == -1 mod p`, and
  `x^2 == 1 mod p`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has an internal draft proof of Wilson's theorem. ROOT-31 and ROOT-32
can point to ROOT-33 for internal support while still requiring external
citations before publication.
