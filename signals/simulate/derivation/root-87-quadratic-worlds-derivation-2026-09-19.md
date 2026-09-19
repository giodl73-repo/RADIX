---
skill: simulate-derivation
topic: root-87-quadratic-worlds-proof
date: 2026-09-19
steps_traced: 19
p1_errors: 0
unstated_approx: 0
---

# ROOT-87 derivation trace

Inputs: ROOT-87 draft and argument trace. Starting expressions are `s²=d`,
`z=a+bs`, `w=c+es`, and `u=r+s_0 sqrt(D)` with `r²-Ds_0²=1`.
Endpoints: norm multiplicativity, inverse, determinant-one action, and exact
rows. The symbol `s_0` here is the integer unit coefficient called `s` in
the draft; no approximation or physical assumption occurs.

## Phases 2-3: map and verification

Every step is EXACT except the two explicit definitions. Verification for
each: algebra YES, sign YES, dimensions NOT APPLICABLE (pure number field),
verdict SOUND. There are no APPROX or PHYSICAL steps.

| ID | From | Operation | To | Type | Specific verification |
|---|---|---|---|---|---|
| S-01 | `(a+bs)(c+es)` | distribute, `s²=d` | `(ac+dbe)+(ae+bc)s` | EXACT | four products collected |
| S-02 | `sigma(a+bs)` | define | `a-bs` | DEFINITION | coordinates unique |
| S-03 | `(a+bs)(a-bs)` | difference of squares | `a²-db²` | EXACT | minus sign retained |
| S-04 | `sigma(zw)` | apply S-01/S-02 | `(ac+dbe)-(ae+bc)s` | EXACT | second coordinate negated |
| S-05 | `sigma(z)sigma(w)` | expand | `(ac+dbe)-(ae+bc)s` | EXACT | matches S-04 |
| S-06 | `zw sigma(zw)` | S-05, commute | `z sigma(z) w sigma(w)` | EXACT | commutative multiplication |
| S-07 | `z sigma(z) w sigma(w)` | S-03 | `N(z)N(w)` | EXACT | norm multiplicativity |
| S-08 | `N(z)=0`, `b!=0` | rearrange | `d=(a/b)²` | EXACT | excluded rational square |
| S-09 | `z sigma(z)=N(z)!=0` | divide | `z[ sigma(z)/N(z) ]=1` | EXACT | inverse in rational coordinates |
| S-10 | `N(u)=±1` | S-09 | `u^-1=±sigma(u)` | EXACT | sign matches norm |
| S-11 | `uv=1`, `u,v in R` | S-07 | `N(u)N(v)=1` | EXACT | integer factors imply ±1 |
| S-12 | `(x+y√D)(r+s_0√D)` | S-01 | `(rx+Ds_0y)+(s_0x+ry)√D` | EXACT | coefficient order checked |
| S-13 | `x'=rx+Ds_0y,y'=s_0x+ry` | matrix form | `A=[[r,Ds_0],[s_0,r]]` | DEFINITION | agrees with S-12 |
| S-14 | `det(A)` | 2x2 determinant | `r²-Ds_0²=1` | EXACT | off-diagonal sign checked |
| S-15 | `A` | adjugate, det 1 | `A^-1=[[r,-Ds_0],[-s_0,r]]` | EXACT | integer inverse, product identity |
| S-16 | `N(zu)` | S-07 and N(u)=1 | `N(z)` | EXACT | each fixed M preserved |
| S-17 | D=2,3,5 seed-unit products | S-01 | `(7,5),(5,3),(38,17)` | EXACT | norms -1,-2,-1 respectively |
| S-18 | `(1+2i)(2+i)` | S-01 with d=-1 | `5i` | EXACT | norms 5×5=25 |
| S-19 | `w=(1+√5)/2` | square and subtract | `w²-w-1=0` | EXACT | coefficients 1/2 exclude w from R |

## Phase 4: fault register

None. P1 0; P2 0; P3 0. No unstated approximations. The inverse formula is
conditional on nonzero norm, and the draft proves that condition; the matrix
inverse is conditional on norm-one unit, as explicitly stated. The exact
checker `scripts/check-quadratic-worlds-cases.py` independently enumerates
small coefficient pairs for S-04–09 and verifies S-12–19 examples.

## Phase 5: amend

No algebraic repair required. Keep the distinct field/order notation and the
explicit D=5 caveat so the correct derivation is not misread as a maximal-order
classification.
