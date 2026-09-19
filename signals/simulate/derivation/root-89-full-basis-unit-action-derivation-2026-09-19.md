---
skill: simulate-derivation
topic: root-89-full-basis-unit-action
date: 2026-09-19
steps_traced: 20
p1_errors: 0
unstated_approx: 0
---

# ROOT-89 derivation trace

Inputs: ROOT-89 draft and argument trace. Start with `omega=(1+sqrt(d))/2`,
`k=(1-d)/4`, `z=x+y omega`, `u=r+s omega`. End with the full-basis action,
integer inverse, branch scaling, visible-basis conjugacy, and exact examples.
There are no approximations or physical assumptions.

## Phases 2-3: derivation map and verification

For each row: algebra YES, sign YES, dimensions NOT APPLICABLE (pure number
field), verdict SOUND. The operation and condition are recorded per row.

| ID | From | Operation | To | Type | Check |
|---|---|---|---|---|---|
| S-01 | `omega=(1+sqrt(d))/2` | square | `omega²=(1+2sqrt(d)+d)/4` | EXACT | factor 4 |
| S-02 | S-01 and `k=(1-d)/4` | substitute | `omega²=omega-k` | EXACT | minus k sign |
| S-03 | `sigma(omega)` | conjugate root | `(1-sqrt(d))/2=1-omega` | EXACT | involution |
| S-04 | `(x+y omega)(x+y(1-omega))` | S-02 | `x²+xy+ky²` | EXACT | cross term positive |
| S-05 | `(x+y omega)(r+s omega)` | distribute | `rx+(xs+yr)omega+ys omega²` | EXACT | four terms |
| S-06 | S-05 | S-02 | `(rx-ksy)+(sx+(r+s)y)omega` | EXACT | both coordinates |
| S-07 | S-06 | matrix form | `A=[[r,-ks],[s,r+s]]` | DEFINITION | entries integral |
| S-08 | `det(A)` | determinant | `r(r+s)+ks²` | EXACT | off-diagonal minus |
| S-09 | S-08 | collect | `r²+rs+ks²=N(u)` | EXACT | matches S-04 |
| S-10 | `A` and `N(u)=±1` | adjugate | `A^-1=N(u)[[r+s,ks],[-s,r]]` | EXACT | reciprocal equals sign |
| S-11 | `N(zu)` | multiplicativity | `N(u)Q_d(x,y)` | EXACT | ROOT-87 law |
| S-12 | `d=5` | k formula | `k=-1`, `Q=x²+xy-y²` | EXACT | correct sign |
| S-13 | `u=omega` for d=5 | S-07/09 | `A=[[0,1],[1,1]], det=-1` | EXACT | phi norm -1 |
| S-14 | `omega²` for d=5 | S-02 | `1+omega` | EXACT | k=-1 |
| S-15 | `u=1+omega` for d=5 | S-07/09 | `A=[[1,1],[1,2]], det=1` | EXACT | squared action |
| S-16 | `(2+omega)(1+omega)` | S-06 | `3+4omega` | EXACT | both norms 5 |
| S-17 | `a+b sqrt(d)` | `sqrt(d)=2omega-1` | `(a-b)+2b omega` | EXACT | basis matrix B |
| S-18 | `B A_visible B^-1` | multiply matrices | `[[a-b,(d-1)b/2],[2b,a+b]]` | EXACT | integer for d odd |
| S-19 | `d=5,a=9,b=4` | S-18 | `[[5,8],[8,13]]` | EXACT | det 1 |
| S-20 | `d=-3,u=omega` | cube and sixth power | `A³=-I`, `A⁶=I` | EXACT | finite-order contrast |

The checker `scripts/check-full-basis-unit-action.py` independently confirms
matrix multiplication, determinant/norm, inverse, and norm scaling over
3,872 bounded unit/pair cases for four positive/negative radicands, plus the
specific basis-change and finite-order rows. It is diagnostic, not a proof
of universality.

## Phase 4: fault register

Empty: P1=0, P2=0, P3=0; unstated approximations 0. The most vulnerable signs
were checked in S-02, S-04, S-08, and S-12. All conditions (squarefree
`d=1 mod4`, unit norm `±1`) are explicit in the draft.

## Phase 5: amend

No derivation repair. Keep `N=-1` as a branch swap, not fixed-M preservation;
keep the imaginary finite-cycle contrast when using “ladder” language.
