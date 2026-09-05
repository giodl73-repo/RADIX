# ROOT-67 Sources

Status: acquisition ledger

## Directly Checked

1. R. A. Mollin and A. Srinivasan, "Pell Equations: Non-Principal Lagrange
   Criteria and Central Norms," Canadian Mathematical Bulletin 55(4), 2012,
   774-782.
   - URL: https://www.cambridge.org/core/services/aop-cambridge-core/content/view/6748FE9661655A02A8A071C4599113CF/S0008439500021809a.pdf/pell_equations_nonprincipal_lagrange_criteria_and_central_norms.pdf
   - DOI: 10.4153/CMB-2011-118-9
   - Source class: peer-reviewed article.
   - Checked support: Section 2 defines square-root continued fraction period
     notation, convergents `A_k/B_k`, complete quotients `P_k,Q_k`, the
     complete-quotient norm identity, period return, and Theorem 2.1 for all
     positive solutions of `x^2 - D y^2 = +/-1` by period parity.
   - Gate result: direct published support for ROOT-64/ROOT-65 theorem
     machinery.

2. AMS/MAA Press page for C. D. Olds, "Continued Fractions," Anneli Lax New
   Mathematical Library 9.
   - URL: https://www.ams.org/books/nml/009/
   - DOI: 10.5948/UPO9780883859261
   - Source class: official publisher metadata and eBook landing page.
   - Checked support: confirms current official AMS/MAA archive identity for
     the Olds volume.
   - Gate result: official source target found.

## Access Attempt

1. AMS Olds PDF endpoint.
   - URL: https://www.ams.org/books/nml/009/nml009.pdf
   - Result: the endpoint exists on the official page but returned an AMS
     "Where Are You From" institutional-routing page in this session, not PDF
     bytes.
   - Gate result: no direct Olds theorem text was acquired.

2. Cambridge Core Olds page.
   - URL: https://www.cambridge.org/core/books/continued-fractions/continued-fractions/9D3E6A23CF441D22D4B0A8F8F039D94F
   - Result: official Cambridge Core book page located through search, but
     direct theorem text was not available through the web extractor.
   - Gate result: no direct Olds theorem text was acquired.

## Bibliographic Targets Remaining

1. R. A. Mollin, "Fundamental Number Theory with Applications," second
   edition, Chapman & Hall/CRC, 2008.
   - Reason: Mollin/Srinivasan explicitly points to Corollary 5.7, page 236,
     for the textbook proof of the period/parity theorem.

2. C. D. Olds, "Continued Fractions."
   - Reason: official AMS/MAA archive page exists, but direct access was
     blocked by institutional routing in this session.

3. Niven/Zuckerman/Montgomery, "An Introduction to the Theory of Numbers."
   - Reason: still a plausible textbook cross-check, but ROOT-67 found a more
     precise book target in Mollin.

## Source Decision

ROOT-67 upgrades the evidence state from "course-note supported, textbook
target open" to "direct peer-reviewed article support plus exact textbook
target." It does not claim that Olds or Mollin book text has been directly
checked.
