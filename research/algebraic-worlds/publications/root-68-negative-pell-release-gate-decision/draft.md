# Negative Pell Release-Gate Decision

Status: release-gate decision
Owner: ROOT-68

## Decision

ROOT keeps the public-release gate open and changes its shape.

The previous "textbook-source check" gate was too source-class-specific.
ROOT methodology requires derivation and source custody for mathematical
claims. Mollin/Srinivasan gives strong direct source custody, but ROOT's
ambition for this theorem is now higher: finish the internal proof ladder
instead of relying on citation strength alone.

ROOT now has:

- direct peer-reviewed article support from Mollin/Srinivasan for the same
  complete-quotient machinery and period-parity classification;
- a partial internal proof chain through ROOT-59, ROOT-60, ROOT-61, and
  ROOT-64.

Therefore ROOT-65 can be promoted from:

```text
publication-facing draft, peer-reviewed article supported, textbook proof
check still pending
```

to:

```text
release-candidate theorem packet, peer-reviewed article supported, internal
proof completion pending
```

## What This Does Not Mean

This does not say ROOT has checked Olds or Mollin's textbook theorem passage.
It also does not say article support alone is the finish line. ROOT's next
move is to prove the theorem internally in a clean ladder.

The direct book targets remain useful cross-check targets:

1. Mollin, "Fundamental Number Theory with Applications," Corollary 5.7, page
   236;
2. Olds, "Continued Fractions," through AMS/MAA or Cambridge Core access;
3. any comparable continued-fractions monograph that states the same theorem
   route.

## Why Article Support Is Not the Whole Finish Line

Mollin/Srinivasan is not a casual reference. It is a peer-reviewed article in
Canadian Mathematical Bulletin. Its preliminary section states the continued
fraction period notation for `sqrt(D)`, defines convergents and complete
quotients in notation close to ROOT's, records the complete-quotient norm
identity, records period return, and states the all-solutions period/parity
theorem for `x^2 - D y^2 = +/-1`.

That covers the exact gates ROOT named as external support:

| Gate | Status after ROOT-68 |
|---|---|
| Complete-quotient norm identity | externally supported; internal proof should be completed |
| Period return | externally supported; internal proof should be completed |
| Negative Pell period parity | externally supported; internal proof should be completed |
| Indexing convention compatibility | mostly settled; proof packet should pin it down |
| Direct textbook proof passage | cross-check target, not the main gate |

## Release Label

ROOT-65 should now carry this status:

```text
release-candidate theorem packet, peer-reviewed article supported, internal
proof completion pending
```

This means the theorem claim is serious enough for a proof-completion pass. It
does not mean a finished PDF, license surface, or public deployment has been
produced.

## Next Action

ROOT-69 should prove the negative Pell theorem internally: complete-quotient
recurrence, convergent norm identity, period return, solution-implies-
convergent, endpoint placement, and parity assembly.

## Boundary

This is a mathematical release-gate decision. It adds no symbolic, mystical,
biological, medical, fertility, pregnancy, embryology, or developmental claim.
