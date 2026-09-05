# Negative Pell Textbook Source Check

Status: source-gate audit, public-release gate preserved
Owner: ROOT-66

## Question

ROOT-65 made the negative Pell period-parity theorem a private
publication-facing draft. The remaining public-release gate was a direct
stable textbook-source check for the continued-fraction facts behind the proof.

ROOT-66 asks whether that gate can be closed now.

## Result

The gate should stay open.

ROOT found strong available support, especially Bosma/Kraaikamp's continued
fractions notes, but did not directly check a stable textbook theorem passage
from Olds, Niven/Zuckerman/Montgomery, or an equivalent published text.

That means ROOT-65 keeps this status:

```text
publication-facing draft, final release gated
```

It does not become:

```text
public-release-ready proof
```

## What Was Checked

Bosma/Kraaikamp's Nijmegen notes are the strongest available check. Their Pell
chapter supplies the exact shape ROOT needs:

- solutions of `x^2 - d y^2 = +/-1` are found among convergents of `sqrt(d)`;
- `sqrt(d)` has the expected symmetric period ending in `2a0`;
- if the period length divides `n + 1`, the nth convergent solves
  `x^2 - d y^2 = (-1)^(n+1)`;
- the `D = 14` example shows even period blocking the negative branch.

This validates ROOT's theorem route at a high confidence level for a private
draft.

## What Was Not Closed

Olds remains the best textbook target because Unger explicitly follows it for
continued-fraction foundations. However, ROOT only checked bibliographic and
snippet-level access, not the theorem passage itself.

Niven/Zuckerman/Montgomery is also a plausible textbook target. It appears in
the peer-reviewed Chiang et al. reference list and in course schedules for
periodic continued fractions and Pell's equation, but ROOT did not directly
check its theorem text.

## Gate Matrix

| Gate | Direct support now | Status |
|---|---|---|
| Negative Pell period-parity statement | Bosma/Kraaikamp, Ikenaga, MathWorld translation | private draft supported |
| Solution implies convergent | Bosma/Kraaikamp plus ROOT-59 | private draft supported |
| Period endpoint sign | Bosma/Kraaikamp and ROOT-64 | private draft supported |
| Complete-quotient norm identity | MathWorld and ROOT-64 derivation sketch | still wants textbook check |
| `Q_L = 1` period return | ROOT-64 with Bosma/Kraaikamp period route | still wants textbook check |
| Stable textbook theorem passage | Olds/Niven targets only | open |

## Decision

ROOT-66 does not demote ROOT-65. The theorem is still coherent and
publication-facing inside the private repo.

ROOT-66 also does not promote ROOT-65 to public-release-ready status. The
remaining gate is narrower:

```text
directly check a stable textbook theorem passage for complete quotients,
period return, and the negative Pell parity criterion.
```

## Next Action

The next negative-Pell work should be a source acquisition/check pulse, not a
new proof packet. It should look for direct access to:

1. Olds, "Continued Fractions";
2. Niven/Zuckerman/Montgomery, "An Introduction to the Theory of Numbers";
3. another stable textbook or monograph with complete-quotient notation and
   negative Pell period parity in the same place.

## Boundary

This is a source-gate audit. It adds no symbolic, mystical, biological,
medical, fertility, pregnancy, embryology, or developmental claim.
