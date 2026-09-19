# ROOT-97 claim and challenge ledger

Baseline: `f1e5409d8523870095f530c557136595d9e05404`. Paths below
are relative to ROOT. `draft.md` is the proof target; a checker is only a
bounded diagnostic. Reviewers should mark each claim independently.

| ID | Exact claim and scope | Proof location | Diagnostic | Reviewer challenge |
|---|---|---|---|---|
| C1 | For squarefree `d!=0,1`, `Q(sqrt(d))` has unique two-coordinate form, conjugation, multiplicative norm and inverses. | `research/algebraic-worlds/publications/root-87-quadratic-worlds-proof/draft.md` §§1–2 | `scripts/check-quadratic-worlds-cases.py` | Does the non-square argument cover negative `d` and all nonzero elements? |
| C2 | Every algebraic integer is in `Z[sqrt(d)]` for `d=2,3 mod 4`, or `Z[(1+sqrt(d))/2]` for `d=1 mod 4`. | `research/algebraic-worlds/publications/root-88-quadratic-integer-ring-proof/draft.md` §§2–4 | `scripts/check-quadratic-integer-ring-cases.py` | Inspect the monic-factor lemma dependency, squarefree denominator argument, and negative-`d` parity case. |
| C3 | In the full `d=1 mod 4` basis, multiplication has matrix `[[r,-ks],[s,r+s]]`, determinant `N(u)`; `N(u)=+1` fixes `M`, `N(u)=-1` swaps `M` and `-M`. | `research/algebraic-worlds/publications/root-89-full-basis-unit-action/draft.md` §§1–4 | `scripts/check-full-basis-unit-action.py` and `scripts/check-quadratic-sequence-crosswalk.py` | Verify inverse integrality, matrix orientation, and basis conjugacy for the index-two visible order. |
| C4 | In full `Z[phi]`, all units are exactly `±phi^n`; norm-one units are `±phi^(2n)`. | `research/algebraic-worlds/publications/root-92-q5-unit-classification/draft.md` | `scripts/check-q5-unit-classification.py` | Recheck every integer `b` possible in `[1,phi)`, both endpoints, and rescaling for negative powers. |
| C5 | For every nonzero integer `M` in full `Z[phi]`, each norm-one orbit has exactly one seed in `[|M|,|M|phi²)`, enumerable via `|b|<2|M|` and a square/parity test. | `research/algebraic-worlds/publications/root-93-q5-norm-orbits/draft.md` | `scripts/check-q5-norm-orbits.py` | Check existence/uniqueness for negative `M`, the strict coefficient bound, perfect-square parity, and `M=0` exception. |
| C6 | For `A=Z[sqrt(5)]` inside `O=Z[phi]`, visible norm-one units have index three; odd nonempty full orbits give one visible orbit, nonzero `4|M` full orbits give three, and `M=2 mod 4` is empty. | `research/algebraic-worlds/publications/root-94-visible-full-orbit-crosswalk/draft.md` | `scripts/check-q5-visible-full-orbits.py` | Verify negative exponents in the mod-2 cycle, free action for `M!=0`, and whether `M=4` really splits three ways. |
| C7 | In `Z[sqrt(3)]`, all units are `±(2+sqrt(3))^n`, none has norm -1; every nonzero fixed-`M` orbit has one finite seed in `[|M|,|M|(2+sqrt(3)))`. | `research/algebraic-worlds/publications/root-95-q3-unit-norm-orbits/draft.md` | `scripts/check-q3-unit-norm-orbits.py` | Check the mod-3 obstruction, interval classification, strict `|b|<2|M|` bound, signed `M`, and zero case. |
| C8 | The two-page sheet reproduces only C2–C7 and does not assert every `M` is represented or single-orbit transitivity. | `scripts/build-q3-q5-unit-orbit-comparison-pdf.py` and ROOT-96 `design.md` | PDF builder; `pdfinfo`, `pdftotext`, raster inspection | Look for a misleading ring/unit label, an unqualified orbit count, or omitted private gate. |

## Deliberate edge cases

| Case | Expected result | Why it matters |
|---|---|---|
| `M=0`, both fields | Only `{0}`; no positive seed interval. | Catches overextension of nonzero theorem. |
| `d=3`, `M=-1` and `M=2` | Empty by squares modulo three. | Catches false norm-minus-one branch/existence. |
| `d=3`, `M=13` | Exactly two norm-one unit orbits. | Refutes single-orbit overclaim. |
| full `d=5`, `M=2` | Empty by parity. | Catches indiscriminate norm solvability. |
| full `d=5`, `M=11` | Exactly two norm-one unit orbits. | Refutes single-orbit overclaim. |
| `d=5`, `M=4` | One full-ring norm-one orbit but three visible-order orbits. | Tests the index-three subgroup rather than only ring membership. |
| full `d=5`, `phi` | Norm -1 and sends `S_M` to `S_-M`. | Catches treating `phi` as a fixed-`M` generator. |

## Source-version control

- Ring and norm criteria: Keith Conrad, [*Factoring in Quadratic Fields*](https://kconrad.math.uconn.edu/math5230f12/handouts/quadraticgrad.pdf), Theorems 3.4 and 3.9. ROOT-88 imports the monic-factor lemma separately; see ROOT-90 `source-custody.md`.
- Full `d=5` fundamental-unit context: Conrad, [*Dirichlet's Unit Theorem*](https://kconrad.math.uconn.edu/blurbs/gradnumthy/unittheorem.pdf), Example 4.15. ROOT-92's interval proof is the actual claim under review.
- Visible Pell examples and `d=3` obstruction: Conrad, [nine-page *Pell's Equation, I* course handout](https://kconrad.math.uconn.edu/math3240s20/handouts/pelleqn1.pdf), Examples 5.5, 5.6, and 6.1. ROOT-94/95 cite this edition.
- Finite generalized-Pell classes: Conrad, [*Pell's Equation, II*](https://kconrad.math.uconn.edu/blurbs/ugradnumthy/pelleqn2.pdf), Corollary 3.5. ROOT-93/95 derive their own concrete half-open intervals and coefficient bounds.

Source links are context and corroboration, not independent review of
ROOT's universal proofs. Edition-specific numbering must be rechecked at
publication time.
