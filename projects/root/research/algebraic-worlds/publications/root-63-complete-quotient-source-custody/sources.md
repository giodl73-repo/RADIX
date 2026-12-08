# ROOT-63 Sources

Status: checked source-custody ledger

## Checked Sources

1. Eric W. Weisstein, "Pell Equation," MathWorld.
   - URL: https://mathworld.wolfram.com/PellEquation.html
   - Source class: online mathematical reference.
   - Supports: continued-fraction convergents, `P_n`/`Q_n` recurrence
     notation, determinant identity, and the identity
     `p_n^2 - D q_n^2 = (-1)^(n+1) Q_(n+1)`.
   - Use boundary: MathWorld is strong for formula cross-checking but not the
     preferred sole publication authority. Its negative-Pell parity convention
     uses an `r` where the closing `2a0` follows the indexed pre-closing block;
     translate before using it in ROOT.

2. Bruce Ikenaga, "The Fermat-Pell Equation," Millersville University.
   - URL: https://sites.millersville.edu/bikenaga/number-theory/fermat-pell-equation/fermat-pell-equation.html
   - Source class: university lecture notes.
   - Supports: periodic form
     `[a0; overline(a1, ..., a_(t-1), 2a0)]`, theorem statement that positive
     solutions of `x^2 - d y^2 = +/-1` are convergents, and period-parity
     classification for the negative Pell equation.
   - Use boundary: good theorem statement in ROOT's convention; still
     lecture-note authority, so pair with a proof-route source or internal
     appendix for publication.

3. Jesse Unger, "Solving Pell's Equation with Continued Fractions,"
   University of Canterbury, 2009.
   - URL: https://ir.canterbury.ac.nz/bitstreams/7f14fb64-bc37-46b8-9d2d-0d705cab0319/download
   - Source class: university report/thesis-style exposition, following C. D.
     Olds for continued-fraction foundations.
   - Supports: proof-oriented period endpoint route, theorem that period
     length parity determines whether the one-period endpoint solves Pell or
     negative Pell, and a PQa-style algorithmic notation for square roots.
   - Use boundary: useful internal proof-route support and source trail to
     Olds; do not treat as the final publication citation without either Olds
     access or an internal proof appendix.

4. Hsin-Te Chiang, Mei-Ru Ciou, Chia-Ling Tsai, Yuh-Jenn Wu, and Chiun-Chang
   Lee, "On negative Pell equations: Solvability and unsolvability in
   integers," Notes on Number Theory and Discrete Mathematics 24(3), 2018,
   10-26.
   - URL: https://nntdm.net/volume-24-2018/number-3/10-26/
   - DOI: 10.7546/nntdm.2018.24.3.10-26
   - Source class: peer-reviewed article.
   - Supports: contemporary context that period-length criteria for negative
     Pell are established, while presenting a separate construction/descent
     approach.
   - Use boundary: cite as modern context and reference trail; it does not by
     itself provide the complete-quotient proof route ROOT is assembling.

## Notation Map

| ROOT item | MathWorld | Ikenaga | Unger | Custody status |
|---|---|---|---|---|
| `D` nonsquare positive integer | `D` | `d` | `D` | aligned |
| `a_0` | `a_0` | `a_0` | `a0` | aligned |
| convergent numerator | `p_n` | `p_n` | `P_n` | rename to ROOT `A_n` in drafts |
| convergent denominator | `q_n` | `q_n` | `q_n` | rename to ROOT `B_n` in drafts |
| complete-quotient numerator | `P_n` | implicit continued-fraction residue | `A_n` in PQa section | source notation conflicts with ROOT convergent `A_n` |
| complete-quotient denominator | `Q_n` | implicit continued-fraction residue | `B_n` in PQa section | source notation conflicts with ROOT convergent `B_n` |
| period length | `r + 1` in ROOT convention | `t` | `m` | translate MathWorld `r`; Ikenaga/Unger align with ROOT full block |

## Promotion Gate

ROOT may promote ROOT-62 toward publication-ready theorem support only after
the draft carries:

1. MathWorld-style formula support or an internal derivation for
   `A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)`;
2. Ikenaga/Unger-style period endpoint support in full-block period notation;
3. a source note warning that `P/Q` letters are overloaded across references;
4. an explicit statement that lecture notes are paired with internal proof
   work rather than standing alone.
