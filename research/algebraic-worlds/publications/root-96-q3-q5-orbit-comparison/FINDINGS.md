# ROOT-96 findings

Status: private rendered comparison complete.

| ID | Finding | Evidence |
|---|---|---|
| F-01 | `d=3` has one integer lattice and no norm-minus-one unit, while `d=5` has a visible/full order split and a norm-minus-one branch swap. | PDF page 1; ROOT-92/94/95 drafts; builder assertions. |
| F-02 | Both nonzero fixed-norm classifications use one canonical seed per norm-one orbit in a finite interval; neither claims every M is represented. | PDF page 2; ROOT-93/95 drafts and checkers. |
| F-03 | `M=13` in `d=3` and `M=11` in `d=5` each exhibit two full-ring orbits. | Builder exact norm/interval checks; ROOT-93/95 checkers. |
| F-04 | In `d=5`, odd-norm full orbits yield one visible orbit and nonzero multiples of four yield three. | ROOT-94 proof and checker; PDF page 2. |
| F-05 | The PDF is two letter-size pages, text-extractable and visually inspected. | `visual-inspection.md`. |
| F-06 | Design review produced no P1/P2 blocker and tightened the branch, basis, and release labels. | `signals/validate/design/root-96-q3-q5-orbit-comparison-design-2026-09-19.md`. |

No new theorem or public-release claim is made.
