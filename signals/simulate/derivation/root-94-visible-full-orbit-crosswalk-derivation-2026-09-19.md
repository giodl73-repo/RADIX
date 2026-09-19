---
skill: simulate-derivation
topic: root-94-visible-full-orbit-crosswalk
date: 2026-09-19
steps_traced: 18
p1_errors: 0
unstated_approx: 0
---

# ROOT-94 derivation trace

Inputs: ROOT-94 draft and argument trace; ROOT-88/89/92/93 exact
interfaces. Start at `sqrt5=2phi-1` and `Q=a²+ab-b²`; end at the
visible/full norm-orbit count crosswalk. No approximation or physical
assumption occurs. All rows: algebra YES, sign YES, dimensions NOT
APPLICABLE, verdict SOUND; conditions are shown in the row.

## Phases 2–3: derivation map and checks

| ID | From | Operation | To | Type | Exact check |
|---|---|---|---|---|---|
| S-01 | `sqrt5=2phi-1` | substitute | `x+y sqrt5=(x-y)+2y phi` | EXACT | even b |
| S-02 | `phi²=1+phi` | multiply phi | `phi³=1+2phi` | EXACT | coefficients |
| S-03 | S-02 | mod2 | `phi³≡1` | EXACT | 2phi vanishes |
| S-04 | phi powers 0,1,2 | mod2 coordinates | `(1,0),(0,1),(1,1)` | EXACT | distinct |
| S-05 | S-03/04, n integer | periodic inverse | `phi^n∈A iff 3|n` | EXACT | phi invertible mod2 |
| S-06 | `N(phi)=-1` | norm parity | `A^×={±phi^(3n)}`, `U_A={±phi^(6n)}` | EXACT | n even |
| S-07 | `phi³=2+sqrt5` | square | `phi^6=9+4sqrt5=5+8phi` | EXACT | norm +1 |
| S-08 | `U_O={±phi^(2n)}` | exponents | `[U_O:U_A]=3` | EXACT | 6Z⊂2Z |
| S-09 | `Q=a²+ab-b²` | mod2 | `a+ab+b` | EXACT | minus=plus mod2 |
| S-10 | four mod2 pairs | evaluate S-09 | only `(0,0)` gives 0 | EXACT | three nonzero give 1 |
| S-11 | a,b even | factor 2 | `Q(a,b)=4Q(a/2,b/2)` | EXACT | homogeneous degree 2 |
| S-12 | `epsilon=1+phi` | ROOT-89 matrix | `(a,b)->(a+b,a+2b)` | EXACT | phi² relation |
| S-13 | S-12 | mod2 cycle | `(1,0)->(1,1)->(0,1)->(1,0)` | EXACT | zero fixed |
| S-14 | `nu=epsilon³` | three powers | `r,r epsilon,r epsilon²∈[m,m nu)` | EXACT | r∈[m,m epsilon) |
| S-15 | `k∈Z` | Euclidean division by 3 | `k=3q+j`, `j=0,1,2` | EXACT | valid negative k |
| S-16 | S-13/15, odd M | even-b filter | one visible exponent class | EXACT | only `(1,0)` |
| S-17 | S-13/15, 4|M, M!=0 | even-b filter | three visible exponent classes | EXACT | zero fixed; free action |
| S-18 | `N(phi)=-1` | multiply | `M->-M`, not fixed M | EXACT | branch sign |

The checker verifies the unit/parity cycles for exponents -30 to 30,
the predicted orbit counts for nonzero norms -50 to 50, and 314
bounded visible-solution reductions. Its M=1,4,11,2 rows are exact
diagnostics, not a proof of S-05 or S-16–17.

## Phase 4: fault register

Empty: P1=0, P2=0, P3=0, unstated approximations 0. The crucial
sign/parity checks are S-06, S-09–13, and S-15–17.

## Phase 5: amend

No algebraic repair remains. Keep full and visible bases, M=0, and
norm-minus-one branch swapping explicit.
