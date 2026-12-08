---
skill: simulate-derivation
topic: root-93-q5-norm-orbits
date: 2026-09-19
steps_traced: 17
p1_errors: 0
unstated_approx: 0
---

# ROOT-93 derivation trace

Inputs: ROOT-93 draft and argument trace, ROOT-92 units and ROOT-89 action.
Start with `Q(a,b)=a²+ab-b²`, `epsilon=1+phi`; end with a finite exact
search for one representative per norm-one orbit for every M!=0. No
approximation or physical assumption occurs. Each row has algebra YES,
sign YES, dimensions NOT APPLICABLE, verdict SOUND; inequalities list
their assumptions.

## Phases 2–3: derivation map and checks

| ID | From | Operation | To | Type | Exact check |
|---|---|---|---|---|---|
| S-01 | `phi²=phi+1` | define epsilon | `epsilon=1+phi>1` | DEFINITION | ROOT-92 |
| S-02 | `N(phi)=-1` | square norm | `N(epsilon)=1` | EXACT | multiplicative |
| S-03 | `epsilon=1+phi` | inverse | `epsilon^-1=2-phi` | EXACT | product 1 |
| S-04 | `z!=0` | choose real sign | `w=±z>0` | EXACT | real embedding |
| S-05 | `epsilon>1,m>0` | Archimedean powers | `m epsilon^n<=w<m epsilon^(n+1)` | EXACT | unique n |
| S-06 | S-05 | multiply epsilon^-n | `m<=r<m epsilon` | EXACT | positive factor |
| S-07 | `N(r)=M`, `r>=m` | solve conjugate | `|r'|=m/r<=1` | EXACT | M!=0 |
| S-08 | `r=a+b phi` | subtract conjugate | `r-r'=b sqrt5` | EXACT | phi-phi'=sqrt5 |
| S-09 | S-07/08 | triangle inequality | `|b|sqrt5<=r+|r'|<m epsilon+1` | EXACT | upper endpoint strict |
| S-10 | `epsilon<3,m>=1` | compare | `m epsilon+1<3m+1<=4m` | EXACT | equality at m=1 allowed in middle |
| S-11 | `sqrt5>2` | compare | `4m<2m sqrt5` | EXACT | m>0 |
| S-12 | S-09–11 | divide positive sqrt5 | `|b|<2m` | EXACT | strict finite bound |
| S-13 | `Q(a,b)=M` | multiply by 4 and complete square | `(2a+b)²=5b²+4M` | EXACT | `4a²+4ab-4b²` |
| S-14 | S-13 | solve signed square root | `a=(t-b)/2`, `t²=5b²+4M`, `t≡b mod2` | EXACT | both signs |
| S-15 | S-12/14 | enumerate and filter | exactly R_M | EXACT | half-open interval |
| S-16 | `r_2=±r_1 epsilon^k`, both positive in interval | sign and ratio | `+=`, `k=0` | EXACT | k>0 crosses top; k<0 crosses bottom |
| S-17 | `N(phi)=-1` | norm multiplicativity | `N(phi z)=-M` | EXACT | branch swap, not preservation |

The exact checker independently enumerates every signed-square-root
candidate for `-50<=M<=50`, M!=0, and reduces 612 bounded solutions
by unit multiplication. It verifies R_1, R_-1, R_2 and R_11. These are
diagnostics; S-04–16 prove the universal result.

## Phase 4: fault register

Empty: P1=0, P2=0, P3=0; unstated approximations 0. The strict
endpoint and inequality directions in S-09–12 and both square-root
signs in S-14 were the load-bearing checks.

## Phase 5: amend

No algebraic repair remains. Retain the exact comparison and M=0
separation in later publication-facing adaptations.
