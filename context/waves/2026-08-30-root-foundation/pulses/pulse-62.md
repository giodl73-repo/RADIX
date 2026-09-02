# Pulse 62: Negative Pell Obstructions

Status: complete

## Aim

Add failure examples for the negative Pell branch so ROOT does not
overgeneralize unit ladders from live branches.

## Changes

- Add ROOT-47 plan, draft, findings, sources, figure plan, and role review.
- Add a negative Pell obstruction SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `negative Pell`, `x^2 - D y^2 = -1`, `seed solution`,
  `unit ladder`, `mod obstruction`, and `period parity gate`.
- Confirm no root decimal approximations appear.
- Confirm boundary language keeps full negative Pell classification
  source-gated.
- Run `git diff --check`.

## Outcome

ROOT now distinguishes unit-generated motion from branch existence: norm-`1`
units can move points on a branch, but they do not create the first solution on
an empty negative Pell branch.
