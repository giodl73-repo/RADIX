# ROOT-97: independent-review handoff

Status: **prepared, not sent; independent review pending**. Private ROOT
material; do not repost or treat as a publication-ready preprint.

## Assignment for a mathematical reviewer

Review the universal arguments independently, not merely the bounded
Python checks or two-page illustrations. Baseline theorem commit:
`f1e5409d8523870095f530c557136595d9e05404` (merged ROOT-96).
This handoff lives in a later commit; if a theorem file changes after that
baseline, the reviewer should identify the new SHA and recheck the affected
claim. Access to the private ROOT repository must be arranged separately.

The shortest reading route is ROOT-87 `draft.md` §§1–4, ROOT-88 `draft.md`
§§2–4, ROOT-89 `draft.md` §§1–4, then ROOT-92, ROOT-93, ROOT-94, and
ROOT-95 `draft.md`. ROOT-90 `source-custody.md` and each packet's
`sources.md` provide source provenance. ROOT-91 and ROOT-96 PDFs are
communication artifacts, not proof substitutes. See `claim-ledger.md` for
exact paths, logical dependencies, counterexample probes, and questions.

Please deliver a written verdict per claim: **correct as stated**, **correct
with a specified repair**, **incorrect**, or **not checked**. Cite the exact
line/section and give a counterexample or missing inference for any objection.
In particular, check the use of the full integer ring versus the visible
order, the distinction between norm-one fixed-`M` actions and norm-minus-one
`M`-to-`-M` bijections, uniqueness of half-open orbit seeds, and the
one-versus-three parity split. Do not infer universal validity from finite
enumeration.

## Separate publication/source review

Check each external citation against the linked edition and claim scope;
assess original-artwork/quotation rights, attribution format, PDF legibility,
and whether the private sample can safely circulate to a specifically
authorized reviewer. Conrad's nine-page *Pell's Equation, I* course handout
numbers the `d=3` and `d=5` unit examples 5.5 and 5.6, while the current
13-page blurb numbers them 5.6 and 5.7. ROOT-94/95 link the former;
ROOT-96 links the latter. Example 6.1 gives the `d=3` negative-norm
obstruction in both. Do not silently mix edition-specific example numbers.

The publication reviewer should record a separate verdict: **private
review-only**, **client-ready with conditions**, **public-ready with
conditions**, or **blocked**, with explicit must-fix items. Even a favorable
publication assessment does not authorize a public release or a TRACKER
pointer update; portfolio approval remains separate.

## Reproduction and current evidence

From the ROOT repository root, run the exact diagnostic scripts:

```powershell
python scripts/check-quadratic-worlds-cases.py
python scripts/check-quadratic-integer-ring-cases.py
python scripts/check-full-basis-unit-action.py
python scripts/check-quadratic-sequence-crosswalk.py
python scripts/check-q5-unit-classification.py
python scripts/check-q5-norm-orbits.py
python scripts/check-q5-visible-full-orbits.py
python scripts/check-q3-unit-norm-orbits.py
python scripts/build-q3-q5-unit-orbit-comparison-pdf.py
git diff --check
```

The checkers enumerate finite ranges and test exact arithmetic, including
signed norms and edge cases. Their success is regression evidence, not a
proof of the universal quantifiers. The builder asserts displayed rows and
reproduces the *content* of
`output/pdf/root-q3-q5-unit-orbit-comparison.pdf`; ReportLab creation
metadata can change the binary hash between builds. Compare page count,
extracted text, and rendered pages, not byte identity. ROOT-96's
`visual-inspection.md` records the private PDF inspection.

## Decision boundary

No independent review has occurred in this pulse. Record reviewer identity,
relevant expertise, date, theorem baseline SHA, scope actually checked,
findings, and disposition in a copy of `review-response-template.md` before
changing any theorem's review status. No source note, AI-simulated role
review, or clean script run can fill that field by implication.
