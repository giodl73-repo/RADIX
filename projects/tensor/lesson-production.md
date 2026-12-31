# TENSOR lesson production

The [400-lesson curriculum](curriculum.html) sets the reading order. Each of the 40 units ends with a workshop or capstone. Two shorter sequences select existing lessons. The [tensor path](tensor-path.html) has 28 steps and the [proof path](proof-path.html) has 16. Preserve lesson filenames and concept anchors when revising a unit. They supply the stable work IDs for FOLIO.

[Study routes](study-routes.json) records the order and teaching notes for units 11–40, the seven stages of the tensor path and the four stages of the proof path. Keep the three book guides, the curriculum, both path pages and the in-lesson path links consistent with those records. The browser’s study checkmarks use lesson filenames. FOLIO keeps route-specific marks independently.

## Completed primes batch

This batch completes the bridge from the finite Euler product to the zero-pair plot. Three existing lessons already anchor it: [Factorization](euler-product.html), [Prime-Power Weights](prime-power-weights.html), and [Waves in the Primes](zeta-waves.html).

| Curriculum slot | Lesson to build | What the reader should be able to do |
| --- | --- | --- |
| 11 | [Complex powers on a log axis](complex-powers.html) | Recover the period of one zeta-zero contribution from its imaginary part. |
| 12 | [Dirichlet series and convergence](dirichlet-convergence.html) | Compare two sample series and bound a tail using the real part of s. |
| 13 | [From finite to infinite Euler products](infinite-euler-product.html) | Identify which terms a prime cutoff omits and explain why the omitted tail tends to zero. |

Slots 14 and 19 already use the results of this batch. The follow-up batch covers [analytic continuation](analytic-continuation.html), [the functional equation](functional-equation.html), and [the critical line](critical-line.html). [One Pair of Zeros](one-zero-pair.html) and the [assessed workshop](primes-workshop.html) complete the ten primes-unit slots. The geometry route now includes [extension of scalars](extension-of-scalars.html), [integral reduction](integral-reduction.html), and [projective coordinates](projective-coordinates.html). The geometry route continues with [smoothness](smoothness.html), [local rings](local-rings.html), and [morphisms](curve-morphisms.html). The [geometry workshop](geometry-workshop.html) completes the unit with a new curve, a coordinate change, and an eight-point assessment that connects point counts to Euler factors.

## Build and review one lesson

1. **Claim a curriculum slot.** Write down the motivating question, prerequisite concepts, and the exact output the learner carries into the next lesson.
2. **Draft the page.** Use the pattern in [One Curve](one-curve.html). Include a prediction, an example with intermediate steps, a graphic or activity that helps answer the question, and a different case with worked feedback.
3. **Review the actual page.** Use the [six roles](.roles/ROLE.md) and [rubric](lesson-rubric.md). Record evidence for each of the eight scores. Check the calculation, links, and the interaction or its printable alternative. Record classroom and research verification only when observed.
4. **Clear the gate.** The total must be at least 24/32, with at least 3/4 for purpose and correctness. Resolve any mathematical error or inaccessible core task flagged as a blocker.
5. **Link the lesson from its curriculum slot.** Add a scorecard to [lesson-scores.json](lesson-scores.json), including the reviewed page hash, evidence by dimension, any open blockers, and the next review check. Scores describe the reviewed page. When the page changes, review it again before refreshing its hash.

Run the following checks from the RADIX root with Python 3.12. The browser checks use the installed FOLIO Playwright package and a local browser executable.

    python projects/tensor/check_lessons.py
    python projects/tensor/check_study.py
    python projects/tensor/verify_examples.py
    node projects/tensor/check_tensor_labs.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
    node projects/tensor/check_study_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"

The score check looks for all 400 lessons and flags missing scorecards, scores below threshold, open blockers and edits made after scoring. The study check follows local links, checks route order and pairs new concept cards with their lessons. The example checks reproduce a selected result or counterexample and look for corresponding text in each of the 400 lessons. The first browser check exercises 21 experiments, including their initial script-free state. The second walks both paths with and without scripts, checks marks against the curriculum and inspects all 100 proof lessons at phone and desktop widths. These checks support editorial review. Mathematical proof and the eight rubric scores still require judgment.

The two-page [workshop handout](output/pdf/two-ways-to-get-zero.pdf) ships with the source. To rebuild it on Windows with ReportLab and the specified local fonts, run the following command. Print the learner sheet and answer key separately.

    python projects/tensor/proof_handout.py --fonts C:/Windows/Fonts

Run `python projects/tensor/package_course.py` to make the standalone browser edition. It runs the three Python checks, follows the local links from the home page and verifies the bytes of each archived file. Keep the generated ZIP outside version control. This package is separate from the FOLIO export.

## Record the reviewed revision

From the RADIX root, use Python to print the page fingerprint. Replace `LESSON.html` with the file being reviewed:

    python -c "from hashlib import sha256; from pathlib import Path; print(sha256(Path('projects/tensor/LESSON.html').read_bytes().replace(bytes([13,10]), bytes([10]))).hexdigest())"

The fingerprint normalizes line endings so the same review can be checked from Windows and Unix. The score registry covers all linked lessons. Their scores are editorial readiness judgments. Classroom rehearsal remains pending.

## Export to FOLIO

FOLIO opens TENSOR's portable HTML by default for lessons, concepts, and routes. The catalog preserves stable work IDs, verifies each file by length and SHA-256, and retains the generated Markdown edition. Concepts and routes use FOLIO's native related-item links, including in the script-free Android view.

TENSOR uses the [FOLIO portable HTML contract](https://github.com/giodl73-repo/folio/blob/main/docs/portable-html.md) and the course theme in course.css. Figures use green for the mathematical object and rust for a selected value, with labels and captions carrying the same information. The HTML keeps each graph inside the reading flow. The exporter supplies default figures and answers in the script-free view, and embeds MathML for annotated equations.

Install the FOLIO web dependencies and install beautifulsoup4, markdownify and Pillow in the Python environment used for the export. From the RADIX root, generate the local staging folder and verify it.

    node projects/tensor/capture_folio_snapshot.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-figures
    python projects/tensor/export_folio.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json --fonts C:/Windows/Fonts --figures C:/src/OCTAVO/.local/tensor-figures
    python projects/tensor/check_publication.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json
    node projects/tensor/check_folio_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-drive/TENSOR C:/src/OCTAVO/catalog/tensor/reading.json

The final browser command opens the staged HTML files in isolated frames without a server. It tests each item at phone width with scripts on and off, then in two columns at 80% text size. Use the FOLIO app itself to check reading controls, saved route progress and the text edition.

The score gate runs before export. Re-capture after editing a lesson and updating its review. To refresh only the affected illustrations, append the source filenames to the capture command. Use data-tex for inline math or data-tex-display on a formula paragraph. Review the rendered math against the browser source. Verify the regular view, the script-free view and the Markdown fallback. Check that all 400 lessons, 400 concepts and 43 routes open and that previous and next follow the selected route.

The staging folder mirrors the eventual Google Drive TENSOR folder. Verify the staged files at the same relative paths under the mounted Drive folder before publishing OCTAVO metadata. Keep earlier digest-qualified files around while their editions are retained. PDF can be a separate print edition.
