# ROOT-68 Sources

Status: release-gate decision ledger

## Primary Decision Source

1. ROOT Research Methodology.
   - Path: `research/METHODOLOGY.md`
   - Source class: repo policy.
   - Relevant rule: mathematical claims need derivation; before public
     release, ROOT must run validation, decide whether PROOF validation is
     required, confirm license/attribution, and exclude unsupported private or
     non-mathematical claims.
   - Decision effect: policy requires proof or standard citation support, not
     a textbook-only citation class.

## Direct Mathematical Support

1. R. A. Mollin and A. Srinivasan, "Pell Equations: Non-Principal Lagrange
   Criteria and Central Norms," Canadian Mathematical Bulletin 55(4), 2012,
   774-782.
   - URL: https://www.cambridge.org/core/services/aop-cambridge-core/content/view/6748FE9661655A02A8A071C4599113CF/S0008439500021809a.pdf/pell_equations_nonprincipal_lagrange_criteria_and_central_norms.pdf
   - DOI: 10.4153/CMB-2011-118-9
   - Source class: peer-reviewed article.
   - Checked support: complete quotients `P_k,Q_k`, convergents `A_k/B_k`,
     complete-quotient norm identity, period return, and Theorem 2.1's
     positive/negative Pell period split.
   - Decision effect: sufficient external standard citation for the theorem
     machinery.

## Enhancement Targets

1. R. A. Mollin, "Fundamental Number Theory with Applications," second
   edition, Chapman & Hall/CRC, 2008.
   - Status: exact target, not checked.
   - Reason: Mollin/Srinivasan names Corollary 5.7, page 236 as a textbook
     proof location.

2. C. D. Olds, "Continued Fractions," Anneli Lax New Mathematical Library 9.
   - URL: https://www.ams.org/books/nml/009/
   - DOI: 10.5948/UPO9780883859261
   - Status: official AMS/MAA metadata checked; direct theorem text not
     acquired in ROOT-67.

## Decision

ROOT should not close the public-release gate yet. ROOT should reframe the gate
from "find a textbook source" to "finish a ROOT-native proof ladder" while
retaining Mollin/Srinivasan as direct peer-reviewed support.

Direct textbook access remains a useful cross-check target, not the main
blocker.
