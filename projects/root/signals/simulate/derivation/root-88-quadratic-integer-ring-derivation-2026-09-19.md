---
skill: simulate-derivation
topic: root-88-quadratic-integer-ring-proof
date: 2026-09-19
steps_traced: 18
p1_errors: 0
unstated_approx: 0
---

# ROOT-88 derivation trace

Inputs: ROOT-88 draft and argument trace; no limiting-cases signal exists.
Start: `z=a+b sqrt(d)`, `a,b in Q`, `d` nonzero squarefree and not 1.
End: integral-coordinate parity split, both ring bases, and index two.
No approximation or physical assumption appears.

## Phases 2-3: map and verification

Each row is verified algebraically YES, sign YES, dimensional consistency NOT
APPLICABLE (pure algebra), verdict SOUND. Conditions are noted where needed.

| ID | From | Operation | To | Type | Verification detail |
|---|---|---|---|---|---|
| S-01 | `z+sigma(z)` | add | `2a` | EXACT | b terms cancel |
| S-02 | `z sigma(z)` | difference of squares | `a²-db²` | EXACT | minus sign retained |
| S-03 | `(t-z)(t-sigma(z))` | expand | `t²-2at+a²-db²` | EXACT | S-01/02 |
| S-04 | `P_z(z)` | substitute | `0` | EXACT | factor t-z |
| S-05 | `T(z),N(z) in Z` | form P_z | monic polynomial in `Z[t]` | DEFINITION | direct integrality criterion |
| S-06 | `x=2a,y=2b` | define | `z=(x+y sqrt(d))/2` | DEFINITION | rational coordinates preserved |
| S-07 | `x²-4N(z)` | S-02/S-06 | `d y²` | EXACT | correct factor 4 |
| S-08 | `y=m/n`, gcd(m,n)=1; `dy² in Z` | divisibility | `n²|d` | EXACT | n² coprime to m² |
| S-09 | `n²|d`, d squarefree | square divisor test | `n=1` | EXACT | sign of d immaterial |
| S-10 | `N(z)` | S-06 | `(x²-dy²)/4` | EXACT | denominator 4 |
| S-11 | `N(z) in Z` | congruence | `x²-dy²=0 mod4` | EXACT | iff with integer x,y |
| S-12 | `y even` | square mod4 | `y²=0`, hence `x²=0 mod4` | EXACT | x even |
| S-13 | `y odd` | square mod4 | `x²=d mod4` | EXACT | d=1 and x odd only |
| S-14 | `omega=(1+s)/2` | rearrange | `s=2omega-1` | EXACT | basis change |
| S-15 | `(x+y s)/2` | S-14 | `(x-y)/2+y omega` | EXACT | equal parity makes coefficient integer |
| S-16 | `omega²-omega` | expand, `s²=d` | `(d-1)/4` | EXACT | polynomial constant `(1-d)/4` |
| S-17 | `m+n omega` | conjugate sum/product | `T=2m+n`, `N=m²+mn+n²(1-d)/4` | EXACT | all integers if d=1 mod4 |
| S-18 | `s=2omega-1` | coefficient parity | `Z[s]={m+n omega:n even}` | EXACT | second coset has odd n; index 2 |

The necessity of integer trace/norm from integrality is not an algebraic
manipulation; it is the Gauss-lemma logical input audited in argument C-05.
The exact checker enumerates 75,690 rational coordinate pairs across ten
positive/negative squarefree values and checks S-10–18 independently.

## Phase 4: fault register

Empty. P1=0, P2=0, P3=0; unstated approximations 0. The potentially easy
sign mistake in S-16 was checked explicitly: `omega²-omega=(d-1)/4`, so the
monic polynomial has constant `(1-d)/4`.

## Phase 5: amend

No derivation repair. Keep the explicit `b=0` rational case and the exact
mod-four parity table when adapting the packet.
