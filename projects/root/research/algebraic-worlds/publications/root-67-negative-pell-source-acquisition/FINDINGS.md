# ROOT-67 Findings

F-01. Official Olds access was located but not acquired. AMS/MAA hosts an
official page for "Continued Fractions" with DOI `10.5948/UPO9780883859261`;
the direct PDF endpoint routed to institutional access in this session.

F-02. Mollin/Srinivasan provides direct peer-reviewed support for the
complete-quotient and period-parity facts ROOT needs.

F-03. Mollin/Srinivasan uses notation close to ROOT: `A_k/B_k` for
convergents, `P_k,Q_k` for complete quotients, and `l(sqrt(D))` for period
length.

F-04. The article's Theorem 2.1 gives the same parity split ROOT needs:
even period gives no negative Pell solution; odd period gives negative Pell
solutions at odd period endpoints.

F-05. The article points to a sharper textbook target than ROOT-66 had:
Mollin, "Fundamental Number Theory with Applications," second edition,
Corollary 5.7, page 236.

F-06. ROOT-65 should be upgraded in wording from "course-note supported" to
"peer-reviewed article supported," but not promoted to public-release-ready
until ROOT explicitly decides that article support satisfies the release gate
or directly checks the named textbook corollary.

## Blockers

- B-01. Direct Olds PDF bytes were not acquired from the AMS endpoint.
- B-02. Mollin textbook Corollary 5.7 was not directly checked.
- B-03. ROOT policy has not yet decided whether peer-reviewed article support
  can replace the previously requested textbook-source check.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.
