# Pulse 47: Two-Square Theorem Assembly

Status: complete

## Aim

Assemble the hard direction of Fermat's two-square theorem from ROOT's
Gaussian proof chain.

## Changes

- Add ROOT-32 plan, draft, findings, sources, figure plan, and role review.
- Add a two-square theorem assembly SVG.
- Update program, product plan, wave, and corpus navigation.
- Record that ROOT-23 can now point to an internal draft proof route, while
  Wilson and publication citations remain open.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `x^2 == -1 mod p`, `p | (x + i)(x - i)`,
  `p = (a + bi)(a - bi)`, `p = a^2 + b^2`, and `Wilson debt`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has an internal draft proof route for the hard direction:
`odd prime p == 1 mod 4 -> p = a^2 + b^2`. Publication still needs Wilson's
theorem citation or proof and final role approval.
