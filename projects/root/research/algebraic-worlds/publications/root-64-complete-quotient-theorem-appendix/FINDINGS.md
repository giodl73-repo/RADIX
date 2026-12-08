# ROOT-64 Findings

F-01. ROOT now has a single notation layer for the negative Pell theorem
appendix:

```text
A_n / B_n = convergent
P_k, Q_k = complete-quotient state
L = full repeated-block period length
```

F-02. The key theorem-support identity is:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

This is the bridge from continued fractions to Pell norms.

F-03. The odd-period direction is now appendix-ready:

```text
L odd
-> Q_L = 1
-> A_(L-1)^2 - D B_(L-1)^2 = -1
```

F-04. The reverse direction is now coherent in ROOT notation:

```text
negative Pell solution
-> convergent A_n / B_n
-> Q_(n+1) = 1 and n + 1 odd
-> L divides n + 1
-> L odd
```

F-05. ROOT-64 upgrades ROOT-62 from structural assembly to theorem-support
appendix status, but it does not remove the public-release caution.

F-06. The remaining public-release caution is narrow: check a stable textbook
source for the detailed complete-quotient algebra and the period-return fact.

## Boundaries

- B-01. ROOT-64 is theorem support, not a public release.
- B-02. It relies on prior gates ROOT-59 and ROOT-61 rather than restating
  their full proofs.
- B-03. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has crossed from pattern recognition into theorem architecture with a
coherent appendix. The next best slice is a publication rewrite of the negative
Pell theorem packet, guarded by one remaining textbook-source check.
