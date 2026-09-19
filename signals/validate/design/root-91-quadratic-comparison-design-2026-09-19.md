---
skill: validate-design
topic: root-91-quadratic-comparison
date: 2026-09-19
reviewer_count: 9
p1_count: 0
p2_count: 0
p3_count: 36
domain_roles_active: [Quadratic-Number-Theory Reviewer, Print-Accessibility Reviewer, Content-Rights Reviewer]
---

# ROOT-91 design review

AI-simulated reviewers, not human experts. Full design input read before
assigning domain experts: `research/algebraic-worlds/publications/root-91-quadratic-comparison-sheet/design.md`.

## BLOCK 0 — content signal catalogue

| Signal phrase | Domain category |
|---|---|
| “`Q(sqrt(d))`, `Z[sqrt(D)]`, and `O_K` are different domains” | quadratic number theory |
| “readable at ordinary print size and in grayscale” | print accessibility |
| “final citations, rights, independent proof review” | content rights and release |
| “ReportLab” and “page count, text extraction, and rendered page images” | PDF implementation/testing |

## BLOCK 1 — expert roster

Fixed stock disciplines:

| Reviewer | Role |
|---|---|
| Architect | Stock |
| Code-Quality | Stock |
| Documentation | Stock |
| Testing | Stock |
| Process | Stock |
| Implementation | Stock |

| Signal detected | Expert added | Reason |
|---|---|---|
| “`Q(sqrt(d))`, `Z[sqrt(D)]`, and `O_K` are different domains” | Quadratic-Number-Theory Reviewer | Domain and matrix labels must preserve exact hypotheses. |
| “readable at ordinary print size and in grayscale” | Print-Accessibility Reviewer | The lattice distinction must survive color loss and downscaling. |
| “final citations, rights, independent proof review” | Content-Rights Reviewer | Private rendering must not imply release clearance or copy third-party content. |
| “ReportLab” and “page count, text extraction, and rendered page images” | No expert needed | Stock Implementation and Testing reviewers cover the builder and PDF checks. |

BLOCK 1 domain count = 3. Every catalogue signal has an expert or a reasoned
disposition.

## BLOCK 1.5 — roster commitment

| Reviewer | Role | Source |
|---|---|---|
| Quadratic-Number-Theory Reviewer | Domain expert | Domain |
| Print-Accessibility Reviewer | Domain expert | Domain |
| Content-Rights Reviewer | Domain expert | Domain |
| Architect | Stock discipline | Stock |
| Code-Quality | Stock discipline | Stock |
| Documentation | Stock discipline | Stock |
| Testing | Stock discipline | Stock |
| Process | Stock discipline | Stock |
| Implementation | Stock discipline | Stock |

Conformance: three Domain rows equal BLOCK 1 count; names exactly match.
Roster committed before findings.

## BLOCK 2 — per-reviewer findings

### Quadratic-Number-Theory Reviewer

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | `d` and positive `D` have different scope. | P3 | Page 1 | Print the positive-`D` condition beside the visible-order card. |
| 2 | Strict inclusion is only universal for `d=1 mod4`. | P3 | Page 1 | Use the `d=5` label directly on the strict-inclusion arrow. |
| 3 | Matrix determinants equal norms even before assuming units. | P3 | Page 2 | Label the unit condition separately from determinant identity. |
| 4 | `d=-3` cycle must not be confused with real Pell growth. | P3 | Page 2 | State “order six” and avoid a ladder arrow. |

### Print-Accessibility Reviewer

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Row color alone cannot encode visible/full membership. | P3 | Page 1 | Add `even y` and `odd y` row labels or a shape distinction. |
| 2 | Grid point labels may be tiny at letter size. | P3 | Page 1 | Label axes and one omega point, not every point. |
| 3 | Matrix typography could crowd the page. | P3 | Page 2 | Use one matrix per card with at least 9-point type. |
| 4 | Footer source text risks low contrast. | P3 | Page 2 | Use dark text and keep footer at least 8-point. |

### Content-Rights Reviewer

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | University source PDFs are not reusable artwork. | P3 | Sources | Draw original lattice and cards; do not import figures. |
| 2 | Private sample can still be mistaken for cleared publication. | P3 | Page 2 | Keep private/release gate visible on both pages. |
| 3 | Theorem anchors are not final citation format. | P3 | Page 2 | Point to ROOT-90 custody ledger for full URLs. |
| 4 | Content license differs from software license. | P3 | Build | Keep output within ROOT's content licensing posture. |

### Architect

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Three layers form a dependency sequence. | P3 | Page 1 | Keep field above order above full ring. |
| 2 | The visual must not imply every field element is integral. | P3 | Page 1 | Use text labels and separate card fills, not one continuous lattice. |
| 3 | Page 2 depends on page 1 basis map. | P3 | Page 2 | Repeat `omega` and `k` definitions near full matrix. |
| 4 | Source and release information compete for space. | P3 | Page 2 | Reserve a fixed lower band for provenance and gate. |

### Code-Quality

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Duplicating computed row literals invites drift. | P3 | Build | Compute matrices/norms from integer inputs and assert outputs. |
| 2 | Unnamed layout constants are hard to adjust. | P3 | Build | Define palette and page geometry constants. |
| 3 | Builder side effects should be narrow. | P3 | Build | Write only the named PDF output. |
| 4 | Unicode math glyphs may fail base Helvetica. | P3 | Build | Use ASCII math labels or an explicitly embedded font. |

### Documentation

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | A PDF needs a reproducible build command. | P3 | Build | Add builder to output README and packet findings. |
| 2 | PDF sources need a discoverable ledger. | P3 | Page 2 | Cite ROOT-90 source custody by path. |
| 3 | Diagram legend must define dot membership. | P3 | Page 1 | State that all dots are full-ring integer pairs. |
| 4 | Reader may confuse “order” with orbit order. | P3 | Page 2 | Say “multiplicative order six” for `d=-3`. |

### Testing

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Rendering success alone does not verify page count. | P3 | Build | Inspect PDF info for exactly two pages. |
| 2 | Text extraction can expose missing glyphs. | P3 | Build | Extract and inspect text from both pages. |
| 3 | Math rows need independent exact checks. | P3 | Build | Run all four ROOT-87–90 checkers. |
| 4 | Layout issues appear only after rasterization. | P3 | Build | Inspect both page images, not just file existence. |

### Process

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Completion requires recorded visual inspection. | P3 | Review | Add page-by-page inspection notes. |
| 2 | ROOT child work and TRACKER pointer must stay separate. | P3 | Handoff | Commit ROOT only in this pulse. |
| 3 | No automated CI is promised. | P3 | Handoff | Report local validation and empty PR checks honestly. |
| 4 | Future public review remains open. | P3 | Page 2 | Keep release gate in packet and pulse. |

### Implementation

| # | Finding | Sev | Section | Recommendation |
|---|---|---|---|---|
| 1 | Existing ReportLab builders offer consistent visual grammar. | P3 | Build | Reuse palette and helper patterns. |
| 2 | Grid coordinates need an explicit origin and scale. | P3 | Page 1 | Use fixed points and label axes `x`,`y`. |
| 3 | Long bottom text may overflow. | P3 | Page 2 | Preallocate cards and inspect raster pages. |
| 4 | Output path should be deterministic. | P3 | Build | Resolve it from script location. |

## BLOCK 3 — synthesis

Overall verdict: APPROVED

P1 blockers: None—proceed to implementation.

P2 conditions: None.

Cross-reviewer consensus: All lenses agree that domain labels, the even/odd
grid encoding, and private release gate carry the main communication risk.
The build should compute rather than copy math rows and should be judged by
page images as well as exact checks.

Strongest signal: the grid must label visible-order membership redundantly,
not by color alone.

## AMEND

1. In design Page 1, require explicit `even y`/`odd y` row labels and a
   printed `d=5` strict-inclusion qualifier; this prevents lattice drift.
2. In design Page 2, reserve a fixed source/release band and repeat `omega`
   and `k` near the full matrix; this protects provenance and readability.
3. In the build contract, require two-page PDF info, text extraction, and
   raster inspection records; this makes visual completion falsifiable.
