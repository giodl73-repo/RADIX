---
skill: simulate-derivation
topic: root-95-q3-unit-norm-orbits
date: 2026-09-19
steps_traced: 18
p1_errors: 0
unstated_approx: 0
---

# ROOT-95 derivation trace

Inputs: ROOT-95 draft and argument trace; ROOT-88/89. Start with
`O=Z[sqrt3]`, norm `a²-3b²`; end with unit group and finite orbit
representatives. There are no approximations or physical assumptions.
All rows: algebra YES, sign YES, dimension NOT APPLICABLE, verdict
SOUND; conditions are recorded where inequalities require them.

## Phases 2–3: derivation map and checks

| ID | From | Operation | To | Type | Exact check |
|---|---|---|---|---|---|
| S-01 | `(a+b√3)(a-b√3)` | expand | `a²-3b²` | EXACT | negative term |
| S-02 | `a²-3b²=-1` | mod3 | `a²≡2 mod3` | EXACT | impossible residue |
| S-03 | `(2+√3)(2-√3)` | product | `1` | EXACT | inverse integral |
| S-04 | v unit, `1<=v<epsilon` | norm one | `v'=1/v∈(0,1]` | EXACT | C-04 |
| S-05 | `v-v'` | subtract | `2b√3` | EXACT | b sign |
| S-06 | S-04/05 | divide | `0<=b<epsilon/(2√3)<2` | EXACT | epsilon<4√3 |
| S-07 | b=0, `a²=1`, v>0 | cases | `v=1` | EXACT | positive sign |
| S-08 | b=1, `a²-3=1` | cases | `a=±2`, both excluded | EXACT | upper epsilon, lower negative |
| S-09 | `epsilon^n<=|u|<epsilon^(n+1)` | rescale | `1<=|u|epsilon^-n<epsilon` | EXACT | inverse integral |
| S-10 | `(2+√3)(a+b√3)` | expand | `(2a+3b)+(a+2b)√3` | EXACT | det 1 |
| S-11 | `M!=0,m=|M|` | sign and rescale | `m<=r<m epsilon` | EXACT | positive interval |
| S-12 | `N(r)=M,r>=m` | conjugate | `|r'|=m/r<=1` | EXACT | no zero |
| S-13 | `r-r'=2b√3` | triangle | `|b|<(m epsilon+1)/(2√3)` | EXACT | upper strict |
| S-14 | `epsilon<4,2√3>3,m>=1` | bound | `|b|<(4m+1)/3<=5m/3<2m` | EXACT | positive denominators |
| S-15 | `a²-3b²=M` | rearrange | `a²=3b²+M` | EXACT | both square-root signs |
| S-16 | S-14/15 | finite enumeration/filter | exactly R_M | EXACT | interval half-open |
| S-17 | `a²≡M mod3` | M=-1 or2 | no solutions | EXACT | residue 2 |
| S-18 | `11²-3·6²`, `16²-3·9²` | evaluate | `13`, `13` | EXACT | distinct seeds |

The checker tests 22 bounded units and 422 bounded norm solutions,
including exact seed cases for M=1,-1,2,13. Its bounded outputs
diagnose the implementation; S-02–16 supply the universal proof.

## Phase 4: fault register

Empty: P1=0, P2=0, P3=0, unstated approximations 0. The
load-bearing strict endpoint, mod-3 sign, coefficient bound, and
two square-root signs were checked in S-02, S-06–08, S-13–16.

## Phase 5: amend

No algebraic repair remains. Preserve the full-ring equality,
norm-minus-one obstruction, and zero-norm separation in later use.
