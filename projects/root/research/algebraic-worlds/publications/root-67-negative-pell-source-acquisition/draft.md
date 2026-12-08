# Negative Pell Source Acquisition

Status: source-acquisition result
Owner: ROOT-67

## Question

ROOT-66 left the public-release gate open because it had not directly checked
a stable textbook theorem passage. ROOT-67 asks whether the missing source can
be acquired or whether the gate can at least be narrowed.

## Result

The gate is narrowed but not fully closed.

ROOT acquired direct published article support from Mollin/Srinivasan. That
article states the complete-quotient setup and the negative Pell period-parity
classification in notation very close to ROOT's notation. It also identifies
Mollin's "Fundamental Number Theory with Applications," second edition,
Corollary 5.7, page 236, as a textbook location for the proof.

ROOT did not directly acquire Olds or Mollin textbook theorem text in this
pulse.

## What Improved

ROOT no longer depends only on course notes and web references for the
complete-quotient machinery. The Canadian Mathematical Bulletin article gives
direct published support for:

- the period form of `sqrt(D)`;
- the convergent recurrence with `A_k/B_k`;
- the complete quotient variables `P_k,Q_k`;
- the norm identity
  `A_{k-1}^2 - D B_{k-1}^2 = (-1)^k Q_k`;
- period return for `P,Q,q`;
- the theorem that negative Pell solutions exist exactly in the odd-period
  branch, with the solutions appearing at odd multiples of the period endpoint.

This is a serious upgrade for ROOT-65.

## What Did Not Close

The Olds book is officially present in the AMS/MAA archive, with an official
AMS page and DOI. The direct PDF endpoint, however, routed this session to an
AMS institutional-access page instead of PDF bytes. ROOT therefore has not
checked the Olds theorem passage.

Mollin's textbook is now the sharper target than Niven/Zuckerman/Montgomery,
because the peer-reviewed article names the exact corollary and page. ROOT has
not checked that book text yet.

## Gate Status

| Gate | ROOT-66 status | ROOT-67 status |
|---|---|---|
| Complete-quotient formulas | course-note/reference supported | direct article supported |
| Period return | course-note/reference supported | direct article supported |
| Negative Pell parity theorem | course-note/reference supported | direct article supported |
| Stable textbook theorem passage | open | exact book target identified |
| Public-release-ready label | no | no |

## Decision

ROOT-65 can now be described as:

```text
publication-facing draft, peer-reviewed article supported, textbook proof
check still pending
```

It should not yet be described as:

```text
public-release-ready proof
```

## Next Action

ROOT-68 should perform a release-gate decision. It should decide whether
direct peer-reviewed article support is sufficient for a private packet's
public-release criteria, or whether ROOT policy still requires direct textbook
proof access to Mollin Corollary 5.7 or Olds.

## Boundary

This pulse is mathematical source custody only. It adds no symbolic,
mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claim.
