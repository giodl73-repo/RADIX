---
skill: validate-design
topic: root-96-q3-q5-orbit-comparison
date: 2026-09-19
reviewer_count: 9
p1_count: 0
p2_count: 0
p3_count: 36
domain_roles_active: [Quadratic-Number-Theory Reviewer, Print-Accessibility Reviewer, Source-and-Release Reviewer]
---

# ROOT-96 design review

AI-simulated design review, not independent human review. Full input read:
`research/algebraic-worlds/publications/root-96-q3-q5-orbit-comparison/design.md`.

## BLOCK 0 — content signal catalogue

| Design signal | Domain |
|---|---|
| Complete units, fixed-norm orbits, and two different integer rings | quadratic number theory |
| Aligned print columns, color-independent labels, and 8-point text | print accessibility |
| Private gate, source custody, and publication clearance | source/release review |
| Builder assertions, PDF extraction and raster inspection | implementation/testing |

## BLOCK 1 — expert selection

| Reviewer | Status / reason |
|---|---|
| Architect | fixed stock discipline |
| Code-Quality | fixed stock discipline |
| Documentation | fixed stock discipline |
| Testing | fixed stock discipline |
| Process | fixed stock discipline |
| Implementation | fixed stock discipline |
| Quadratic-Number-Theory Reviewer | selected: exact group and orbit distinctions |
| Print-Accessibility Reviewer | selected: readable side-by-side print artifact |
| Source-and-Release Reviewer | selected: private gate and attribution |

The implementation/testing signal is covered by the fixed stock reviewers;
no further domain reviewer is needed for it. Three domain experts selected.

## BLOCK 1.5 — committed roster

| Order | Reviewer | Kind |
|---:|---|---|
| 1 | Quadratic-Number-Theory Reviewer | domain |
| 2 | Print-Accessibility Reviewer | domain |
| 3 | Source-and-Release Reviewer | domain |
| 4 | Architect | stock |
| 5 | Code-Quality | stock |
| 6 | Documentation | stock |
| 7 | Testing | stock |
| 8 | Process | stock |
| 9 | Implementation | stock |

Roster count is nine; the first three match BLOCK 1 domain selection.

## BLOCK 2 — reviewer findings

Every finding below is P3, to be handled in the rendering contract.

| Reviewer | # | Finding | Sev | Targeted amendment |
|---|---:|---|---|---|
| Quadratic-Number-Theory | 1 | `phi` has norm -1, so it does not fix nonzero M. | P3 | Label the M-to-minus-M arrow. |
| Quadratic-Number-Theory | 2 | `d=5` full and visible unit groups differ. | P3 | Print both generators and bases. |
| Quadratic-Number-Theory | 3 | A two-orbit example does not imply every M has two orbits. | P3 | Call examples witnesses only. |
| Quadratic-Number-Theory | 4 | Zero needs its own orbit rule. | P3 | Put M=0 outside the interval theorem. |
| Print-Accessibility | 1 | Color cannot be the only column cue. | P3 | Label fields in both headers. |
| Print-Accessibility | 2 | Matrices can become cramped. | P3 | Use compact one-line matrices at 9 points. |
| Print-Accessibility | 3 | Footnotes may disappear in print. | P3 | Keep source/gate bands above 8 points. |
| Print-Accessibility | 4 | Long equations may wrap ambiguously. | P3 | Use separate lines and verify rasters. |
| Source-and-Release | 1 | Internal proofs are not outside review. | P3 | Say independent review open. |
| Source-and-Release | 2 | Conrad notes must not be reused as art. | P3 | Draw original cards only. |
| Source-and-Release | 3 | Source shorthand needs a custody pointer. | P3 | Name local source map in footer. |
| Source-and-Release | 4 | Private PDF may be mistaken for release. | P3 | Repeat private gate each page. |
| Architect | 1 | The comparison needs the same row sequence. | P3 | Align ring, units, action, examples. |
| Architect | 2 | The visible-order exception is easy to miss. | P3 | Reserve a distinct crosswalk card. |
| Architect | 3 | Proof inputs differ from rendered claims. | P3 | Separate source and example bands. |
| Architect | 4 | The pages need independent reading order. | P3 | Repeat field labels on page 2. |
| Code-Quality | 1 | Hard-coded examples could drift. | P3 | Assert norm identities. |
| Code-Quality | 2 | Matrix text could drift from arithmetic. | P3 | Assert matrices before drawing. |
| Code-Quality | 3 | Magic output locations are fragile. | P3 | Resolve from script path. |
| Code-Quality | 4 | Font helpers can obscure contrast. | P3 | Centralize palette and text helper. |
| Documentation | 1 | `M` must be defined. | P3 | Define it as integer norm target. |
| Documentation | 2 | `epsilon` differs by column. | P3 | Label epsilon-3 and epsilon-5. |
| Documentation | 3 | Full/visible terminology needs a key. | P3 | Define the two rings on page 1. |
| Documentation | 4 | Examples need coordinates identified. | P3 | Print each basis beside its pairs. |
| Testing | 1 | Success exit alone does not establish PDF layout. | P3 | Inspect both raster pages. |
| Testing | 2 | A missing glyph could hide mathematics. | P3 | Inspect extracted text. |
| Testing | 3 | Page overflow is possible. | P3 | Check page count and image bounds. |
| Testing | 4 | Orbit count claims need exact fixtures. | P3 | Run ROOT-92–95 checkers. |
| Process | 1 | Child repo work and TRACKER pointer differ. | P3 | Keep TRACKER untouched. |
| Process | 2 | Private status can be lost during merge. | P3 | Verify repo visibility. |
| Process | 3 | Review artifacts should be committed with PDF. | P3 | Include design and inspection note. |
| Process | 4 | Release signoff remains external. | P3 | Leave explicit gate. |
| Implementation | 1 | ReportLab dependency may be missing. | P3 | Run builder and record result. |
| Implementation | 2 | Coordinate formulas must be exact. | P3 | Assert all displayed rows. |
| Implementation | 3 | PDF can render differently than source. | P3 | Use raster inspection. |
| Implementation | 4 | Output directory may not exist. | P3 | Create its parent in builder. |

## BLOCK 3 — synthesis

Verdict: **APPROVED WITH CONDITIONS** for a private rendering. P1: none.
P2: none. Consensus: exact branch and basis labels are the main correctness
boundary; the most important signal is that `phi` switches M and -M while
the visible order has an index-three norm-one subgroup. No reviewer grants
public release or independent proof signoff.

AMEND: (1) print distinct full/visible groups and M-branch labels;
(2) assert the displayed rows and inspect both raster pages;
(3) repeat the private gate and source-custody pointer on both pages.
