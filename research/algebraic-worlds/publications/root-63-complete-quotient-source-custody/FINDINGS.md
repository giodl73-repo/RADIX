# ROOT-63 Findings

F-01. ROOT-62's publication gate can be narrowed. The missing item is not the
period-parity theorem statement; it is source custody for the complete-quotient
machinery that makes the internal proof architecture auditable.

F-02. MathWorld directly supports the recurrence notation for `P_n`, `Q_n` and
the convergent norm identity:

```text
p_n^2 - D q_n^2 = (-1)^(n+1) Q_(n+1)
```

ROOT can use this as formula support, but should not make MathWorld the only
publication-grade theorem authority.

F-03. Ikenaga aligns best with ROOT's period convention:

```text
sqrt(d) = [a0; overline(a1, ..., a_(t-1), 2a0)]
```

Under that full-block convention, Ikenaga states the negative Pell branch is
empty for even `t` and populated by prescribed convergents for odd `t`.

F-04. Unger gives a proof-route source trail for the one-period endpoint:

```text
period length m odd
-> endpoint convergent p_(m-1) / q_(m-1)
-> p_(m-1)^2 - D q_(m-1)^2 = -1
```

This supports ROOT's odd-period direction and points toward the Olds textbook
source ROOT should check next.

F-05. The main notation hazard is letter collision. MathWorld uses `p_n/q_n`
for convergents and `P_n/Q_n` for complete quotients. Unger uses `P_n/q_n` for
convergents and `A_n/B_n` for the PQa algorithm. ROOT drafts must state their
own notation before citing formulas.

F-06. Chiang et al. 2018 is useful peer-reviewed context, but it does not close
ROOT's complete-quotient proof route. It belongs in the source trail, not as a
replacement proof.

F-07. ROOT can now choose a precise next action: write a theorem-support
appendix that derives or cites the complete-quotient identity and period-return
facts in ROOT notation.

## Boundaries

- B-01. ROOT-63 is source custody, not a new theorem proof.
- B-02. ROOT-63 does not promote ROOT-62 to public release by itself.
- B-03. Any publication draft must carry the period-index translation from
  MathWorld to ROOT.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has enough checked source structure to stop treating negative Pell parity
as a vague textbook fact. The next packet should be a theorem-support appendix
that writes the complete-quotient machinery in ROOT's own notation and cites
each imported fact explicitly.
