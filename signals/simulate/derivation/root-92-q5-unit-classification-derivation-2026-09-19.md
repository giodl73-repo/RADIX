---
skill: simulate-derivation
topic: root-92-q5-unit-classification
date: 2026-09-19
steps_traced: 18
p1_errors: 0
unstated_approx: 0
---

# ROOT-92 derivation trace

Inputs: ROOT-92 draft and argument trace, ROOT-88 full basis, ROOT-89 norm
criterion. Starting point: `phi=(1+sqrt(5))/2`, `O=Z[phi]`. Endpoint:
`O^×={±phi^n}` and norm-one subgroup `±phi^(2n)`. No approximations or
physical assumptions occur. Each row is exact, algebra/sign YES,
dimension NOT APPLICABLE, verdict SOUND; interval rows name their required
strict bounds.

## Phases 2–3: map and step checks

| ID | From | Operation | To | Type | Exact check |
|---|---|---|---|---|---|
| S-01 | `phi=(1+sqrt5)/2` | square | `phi²=(3+sqrt5)/2=phi+1` | EXACT | `5+1=6` numerator |
| S-02 | `phi` | conjugate | `phi'=(1-sqrt5)/2=1-phi` | DEFINITION | conjugation involution |
| S-03 | `phi phi'` | product | `(1-5)/4=-1` | EXACT | negative sign |
| S-04 | `phi(phi-1)` | S-01 | `phi²-phi=1` | EXACT | inverse integral |
| S-05 | `(a+b phi)(a+b phi')` | distribute | `a²+ab(phi+phi')+b²phi phi'` | EXACT | cross term |
| S-06 | S-05 | S-02/03 | `a²+ab-b²` | EXACT | minus b² |
| S-07 | `N(v)=±1`, `v>0` | solve conjugate | `|v'|=1/v` | EXACT | absolute norm |
| S-08 | `v=a+b phi` | subtract conjugates | `v-v'=b sqrt5` | EXACT | coefficient sign |
| S-09 | S-07/08, `v<phi` | triangle bound | `|b|sqrt5<phi+1` | EXACT | one strict endpoint |
| S-10 | `phi+1=(3+sqrt5)/2` | compare with `2sqrt5` | `3<3sqrt5`, hence `phi+1<2sqrt5` | EXACT | sqrt5>1 |
| S-11 | S-09/10, `b` integer | divide | `b∈{-1,0,1}` | EXACT | strict `<2` |
| S-12 | `b=0`, `1<=a<phi<2` | integer interval | `a=1` | EXACT | lower included |
| S-13 | `b=1`, `1<=a+phi<phi` | subtract phi | `1-phi<=a<0`, no integer | EXACT | `-1<1-phi` |
| S-14 | `b=-1`, `1<=a-phi<phi` | add phi | `1+phi<=a<2phi`, only `a=3` | EXACT | `3/2<phi<2` |
| S-15 | `a=3,b=-1` | S-06 | `N(3-phi)=9-3-1=5` | EXACT | not ±1 |
| S-16 | `phi^n<=w<phi^(n+1)` | multiply by integral `phi^-n` | `1<=w phi^-n<phi` | EXACT | phi positive |
| S-17 | S-12–16 | only interval unit 1 | `w=phi^n`, `u=±phi^n` | EXACT | sign restored |
| S-18 | `N(phi)=-1`, `N(-1)=1` | norm multiplicativity | `N(±phi^n)=(-1)^n` | EXACT | works for n<0 |

The exact checker tests interval membership without floating point and
enumerates 56 units in `[-500,500]^2`, all among signed powers up to
exponent 20. It checks both norm signs for exponents -20 through 20.
Finite diagnostics do not replace S-07–17's universal argument.

## Phase 4: derivation fault register

Empty: P1=0, P2=0, P3=0, unstated approximations 0. The vulnerable
points—`phi phi'` sign, strict upper endpoint, `b=-1` norm, and negative
exponent rescaling—were checked in S-03, S-09, S-15, S-16.

## Phase 5: amend

No algebraic repair remains. Preserve the interval's half-open endpoints
and the `N=-1` parity distinction in all publication adaptations.
