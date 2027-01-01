# TENSOR acceptance

Reviewed locally on RADIX base `cb6f98b`.

- `python projects/tensor/count_points.py 5 7 13` returned eight points for each prime and traces −2, 0, and 6. The traces agree with the coefficients of the linked newform.
- Runs with `2` and `9` each returned exit code 2 and reported that an odd prime was required. Rerunning with `5 7` recovered the documented output.

The check covers the worked example. The arithmetic tensor geometry papers and the Lean declarations remain open for review.

## Illustrated shared-bit lesson

Using Edge headless, loaded `projects/tensor/shared-bit.html` with a temporary test script and dispatched slider input at 0%, 50%, and 100%. The displayed costs were 1.000, 1.161, and 1.500. No horizontal overflow was reported in the 390- and 1250-pixel window checks. The lesson uses the shared-index definition in §1.1 of the December preprint. The arithmetic comparison and the classroom timing have yet to be reviewed.

## Two routes to one Euler factor

Edge headless exercised the three prime controls at window widths of 390 and 1250 pixels. Each grid had seven affine points and the three displayed polynomials were 1 + 2T + 5T², 1 + 7T², and 1 − 6T + 13T². Neither window check reported horizontal overflow. The 15-minute plan is an estimate pending classroom use.

## Waves in the primes

Edge headless verified the set of jumps through 10, weights at 8 and 9, distinct curves at 0, 1, and 10 zero pairs, finite path coordinates, and no horizontal overflow at width settings of 390 and 1250. The classroom timing is an estimate.

## Frobenius counts by fixing points

Edge headless exercised both prime controls at width settings of 390 and 1250. At 5, the eight fixed points and twelve swapped pairs gave 32 points over the quadratic extension. At 7, eight fixed points and 28 swapped pairs gave 64. Both enumerations agreed with the polynomial predictions and neither width check reported horizontal overflow. The classroom timing is an estimate.

## Browser course and integer jets

The browser homepage links 100 concept explanations across ten topic pages. An HTML parser verified unique anchors and local targets across all 17 HTML pages. Edge headless confirmed the homepage search starts at 100 entries, finds shtuka references, and reports zero for an unmatched term. The jet slider returned residues 2, 5, 14, and 68 and exposed one through four digits respectively. The jet lesson cites three files at gln revision 9924a353b78b2920c20fdf585ae0e302d6206451. Its connection to those files is expository.

## Instructor guide and review panel

On RADIX base cb6f98b with the local TENSOR changes, Python HTML and Markdown metadata checks passed for local links in 18 browser pages and six indexed role cards. Rechecked the worksheet's congruence lifts and the polynomial root modulo 49. Classroom timing, keyboard walkthroughs, and a print rehearsal remain pending.

## Full curriculum and first Euler-product lesson

The 100-lesson plan lists ten units and links the seven available lessons. Python checked the ordered lesson count and local links across 20 browser pages. Edge headless exercised all 27 exponent combinations in the new Euler-product lesson and confirmed that the products were unique, included 90 and 900, and excluded 7 and 8.

## Prime-power weights lesson

Edge headless checked the weights at 8 and 9, the zero weight at 12, the cumulative weight for powers of 2 through 16, and the jump at 25 in the powers-of-5 view. Plot coordinates were finite and no horizontal overflow was reported at width settings 390 and 1250. The lesson is linked between the Euler-product and zeta-wave lessons.

## One Curve visualization revision

Edge headless checked zero, one, and two real roots at x = 1/2, 1, and 2. The finite grid had seven affine points for both 5 and 7, with the illustrated x = 2 column showing 1 and 4 modulo 5 and no roots modulo 7. Advancing the projective slider moved the tracked markers closer to the origin. No horizontal overflow was reported at width settings 390 and 1250.

## Learning paths across the eight lessons

All eight lessons now give readers a reason to read and a link to where they use the result. The seven lessons following the One Curve model also explain why their central worked example was chosen. Python verified eight unique learning-path sections and local link and fragment targets across 22 browser pages. Learner comprehension remains to be observed.

## FOLIO math migration

Annotated the main formulas in all 12 current lessons. The local export passed the 12 lesson score checks and regenerated the OCTAVO catalog. Folio resolved all 117 records, checked their hashes and artwork, and rendered all 28 annotated equations with MathML at a 390-pixel browser viewport, with no TeX fallback. Interactive plots and controls remain in the browser course. Static figure export is pending.

## Portable illustrated edition

The One Curve pilot uses FOLIO's folio.lesson-html.v1 contract and the existing TENSOR course theme. OCTAVO registers the illustrated edition on the existing lesson ID with its own byte length and SHA-256. A phone-width Edge replay opened the edition, switched the finite grid from modulo 5 to modulo 7, verified frame isolation, and returned to Markdown. A second replay disabled lesson scripts and verified the seven pre-rendered finite-field points and hidden controls. FOLIO's Drive reader tests passed, and the Android debug APK was built and checked. No phone was connected for a device trial.

## Portable HTML migration

All 117 OCTAVO TENSOR records now have a portable HTML edition and retain Markdown as a generated alternative. The 12 scored lessons include their 28 annotated equations as MathML, interactive HTML, and script-free default states. Browser checks exercised the 12 editions in both modes and one tensor-map control. FOLIO's media endpoint returned the expected byte length and digest for all 117 HTML files. Native route and concept links opened the intended lesson with document scripts enabled and disabled. Phone testing and Drive release remain pending.

## Primes unit bridge lessons

Complex Powers on a Log Axis, Dirichlet Series and Convergence, and From Finite to Infinite Euler Products scored 29, 28, and 29 out of 32. Browser checks covered two log-axis rotations, the σ = 2 and σ = 3/2 tail bounds, the harmonic boundary, and the cutoff changes at width settings of 390 and 1250. The FOLIO check followed the new native route links, exercised all three live controls, and opened each script-free edition. OCTAVO stages 120 records with 15 passing lessons. The Drive release and classroom trial remain pending.

## Analytic continuation and zeta symmetry

The three new lessons scored 28, 29, and 29 out of 32. Browser checks covered geometric partial sums and the pole, both reflections at width settings of 390 and 1250, and the change from four positions to two on the critical line. FOLIO opened all three in sequence, ran the relevant controls, and rendered each script-free edition. OCTAVO stages 123 records with 18 passing lessons.

## Primes unit completed

All ten primes-unit lessons now have scored HTML editions. The single-pair lesson and workshop scored 29 and 28 out of 32. Browser tests checked the two pair periods, the 8, 9, and 11 jump positions, and the worked key at narrow and wide widths. FOLIO opened both from the route and displayed both static graphics and MathML with lesson scripting disabled. OCTAVO stages 125 records with 20 passing lessons. The classroom trial and Drive release remain pending.

## Prime-wave seminar guide and checklist

The seminar now explains the purpose and checkpoints of three stages: build the prime-power staircase, isolate a wave from one zero pair, and interpret the plot in the workshop. The route lists the prerequisite and ten unit lessons in order. FOLIO browser checks verified checked-off lessons, previous and next navigation, persistence after reload, and resuming the first incomplete lesson. The route controls also worked with document scripts disabled. The Android APK rebuilt and passed asset verification. Phone testing and Drive release remain pending.

## Geometry route bridge lessons

Extension of Scalars, Reduction of an Integral Model, and Projective Coordinates scored 28, 29, and 29 out of 32. Browser checks verified the field selector, finite square table, and two markers approaching their common projective point at narrow and wide widths. FOLIO opened the geometry guide and followed the ordered new lessons, checked the interactions, and rendered their script-free editions with MathML. OCTAVO stages 128 items with 23 passing lessons.

## Smoothness, local rings, and morphisms

The three lessons scored 29, 28, and 28 out of 32. Edge checks at 390 and 1250 pixels covered the curve selector, truncation slider, and translated-point selector. FOLIO opened each lesson from the nine-item geometry checklist and rendered its script-free edition with MathML. The smoothness graph also appeared in the script-free edition. OCTAVO stages 131 records with 26 passing lessons. Classroom testing and Google Drive release remain pending.

## Geometry unit completed

The Geometry Workshop scored 29 out of 32 and completes the ten-lesson unit. Independent enumeration confirmed the counts at 5 and 7. Edge verified every grid column and the answer key at 390 and 1250 pixels. FOLIO opened the workshop from the ten-item checklist and displayed the static graph and MathML with lesson scripts disabled. OCTAVO stages 132 records with 27 passing lessons. Classroom testing and Drive release remain pending.

## Finite fields route opened

The field construction and square-count lessons each scored 29 out of 32. Browser checks covered all nine states of each control and the worked keys at 390 and 1250 pixels. Independent enumeration confirmed 4 and 16 completed curve points. Both pages opened from the new three-item FOLIO route with interactive and script-free graphics and MathML. OCTAVO stages 135 records with 29 passing lessons. Classroom testing and Google Drive release remain pending.

## Frobenius orbits and field of definition

The lesson scored 29 out of 32. Browser checks covered all six extension degrees at 390 and 1250 pixels. Independent enumeration confirmed 64 completed curve points over the degree-four field. FOLIO opened the interactive lesson and its script-free diagram and MathML from the four-item checklist. OCTAVO stages 136 records with 30 passing lessons. Classroom testing and Google Drive release remain pending.

## Frobenius trace and extension counts

Both lessons scored 29 out of 32. Direct enumeration confirmed the quadratic and cubic counts at 5 and 7. Browser checks covered both prime settings, five recurrence settings, and the worked answers at 390 and 1250 pixels. FOLIO opened both lessons from the six-item checklist and displayed their interactive and script-free editions with MathML. OCTAVO stages 138 records with 32 passing lessons. Classroom testing and Google Drive release remain pending.

## Hasse’s bound

The lesson scored 29 out of 32. Browser checks verified all four intervals, the equality example at 49, and the worked key at 390 and 1250 pixels. FOLIO opened the lesson from the seven-item checklist and showed the diagram and MathML in both editions. OCTAVO stages 139 records with 33 passing lessons. Classroom testing and Google Drive release remain pending.

## Route catalog orientation and previews

First Class is the three-lesson orientation. The five study routes include a main sequence from Prime-wave Seminar through Geometry and Finite Fields, plus a precision workshop and a parallel tensor track. All six route records expose full covers, thumbnails, previews, and links to related routes. The local FOLIO adapter verified every cover binding. Browser checks at 390 and 1250 pixels verified six loaded covers and visible previews, the three-step First Class checklist, and navigation from First Class to the seminar. OCTAVO stages 139 records. Google Drive release remains pending.

## Curve zeta functions and reciprocal roots

Both lessons scored 29 out of 32. Verified the first three logarithmic-derivative coefficients, reciprocal zeros at 5 and 7, and noncancellation at the poles. Browser checks covered all diagram settings and answers at 390 and 1250 pixels. FOLIO opened both lessons from the nine-item checklist and showed MathML and static figures in the script-free editions. OCTAVO stages 141 records with 35 passing lessons. Classroom testing and Google Drive release remain pending.

## Finite fields unit completed

The Extension-Count Workshop scored 28 out of 32 and completes the ten-lesson unit. Independent enumeration over the cubic field confirmed 324 completed points. Browser checks covered the checkpoint diagram and ten-point answer key at 390 and 1250 pixels. Folio opened the workshop from the ten-item checklist and displayed MathML and the static diagram in its script-free edition. Octavo stages 142 records with 36 passing lessons. Classroom testing and Google Drive release remain pending.

## First-use concepts in Two Routes

Reader feedback identified the need to explain the two meanings of aₚ, the modular form, Frobenius, and the Euler factor during the worked example. The revised lesson scored 28 out of 32. Edge verified all three prime settings and twelve concept targets at 390 and 1250 pixels. Folio opened the Frobenius trace card from an inline link in the interactive edition and from Lesson references in the script-free edition, and browser Back returned to the lesson. The first-use check is now in the lesson rubric. The release is staged locally in Octavo.

## First-use concept audit across the published lessons

Reviewed all 36 linked lessons in curriculum order. Added concise definitions and concept links to the 35 lessons beyond the revised Two Routes lesson. Completed the Hasse’s bound concept card. The exporter now rejects a lesson concept reference if its source page and anchor are absent from the concept registry. Browser preflight opened all 36 Folio lessons in each edition and verified 122 per-lesson concept references per edition. Four sample references in each edition opened their card and returned to the lesson. All 36 rubric checks pass. The release is staged locally in Octavo.

## Modular forms and L-functions route opened

The upper-half-plane and weight-and-level lessons each scored 29 out of 32. Independently checked the transformed inputs and multipliers, and verified both diagrams and worked answers at 390 and 1250 pixels. Folio showed the seventh route card with its thumbnail and preview, a three-item checklist, and concept navigation in both the interactive and script-free editions. Octavo stages 145 records with 38 passing lessons. Classroom testing and Google Drive release remain pending.

## Fourier coefficients and cusp forms

Both lessons scored 29 out of 32. Independently expanded the level-32 product through degree 13. Browser checks covered every diagram setting and worked answer at 390 and 1250 pixels. Folio opened both lessons from the five-item checklist and verified diagrams, MathML, and concept navigation in both reading editions. Octavo stages 147 records with 40 passing lessons. Classroom testing and Google Drive release remain pending.

## Hecke operators and newforms

Both lessons scored 29 out of 32. Expanded the level-32 product through q^25, then checked the five Hecke outputs against the eigenvalue example. Browser checks verified all settings and worked answers at 390 and 1250 pixels. Folio opened both lessons from the seven-item checklist, with diagrams, MathML, and concept navigation in both reading editions. Octavo stages 149 records with 42 passing lessons. Classroom testing and Google Drive publication remain pending.

## Local factors and the global L-function

Both lessons scored 29 out of 32. Verified the characteristic-two coordinate change, enumerated the four trace inputs, and checked the reciprocal and product coefficients. Browser checks covered every setting and worked answer at 390 and 1250 pixels. Folio opened both lessons from the nine-item checklist and verified their diagrams, math, and concept navigation in both editions. Octavo stages 151 records with 44 passing lessons. Classroom testing and Google Drive publication remain pending.

## Modular forms unit completed

The Modularity Workshop scored 28 out of 32 and completes the ten-lesson unit. Independent point enumeration and product truncation both gave 2 at 17. Browser checks covered the checkpoint diagram and ten-point key at 390 and 1250 pixels. Folio opened the lesson from the ten-item checklist and verified the concept link in both editions. Octavo stages 152 records with 45 passing lessons. Classroom testing and Google Drive publication remain pending.

## Local arithmetic and jets route opened

Valuations and Completions both scored 29 out of 32. Verified six compatible inverses of 2 and every diagram state and worked answer at 390 and 1250 pixels. The existing precision route keeps its ID and now has three ordered lessons. Folio showed both new lessons with figures, MathML, and working concept links in the interactive and script-free editions. Octavo stages 154 records with 47 passing lessons. Classroom testing and Google Drive publication remain pending.

## Associated graded layers and simple root lifting

Both lessons scored 29 out of 32. Independently checked the carry identities and enumerated all lifts modulo 49 and 343. Browser checks covered all diagram states and worked answers at 390 and 1250 pixels. Folio opened both lessons from the five-item checklist, with figures, math, and concept navigation in both editions. Octavo stages 156 records with 49 passing lessons. Classroom testing and Google Drive publication remain pending.

## 100-lesson curriculum complete

When the derivative vanishes and Ordinary Taylor Jets each scored 29 out of 32. Added 49 compact illustrated lessons with first-use links and worked transfer exercises. All 100 curriculum slots now have passing scorecards. The 11 Folio routes cover every lesson and Octavo stages 211 records, including the 100 concepts. Folio verified all catalog image bindings. Browser checks opened every lesson and route at 390 and 1250 pixels, verified 278 concept references per edition, and opened sample concept pages in both editions. All 49 new standalone diagrams and worked answers were checked at both widths. The research readings identify the source statements and their scope. Classroom testing and Google Drive publication remain pending.

## Three-volume course and TENSOR publication preflight · 2026-12-31 UTC

The local changes were reviewed against these bases. No revision was published.

| Repository | Base revision |
| --- | --- |
| RADIX | `cb6f98befcb150b4ae94f54240eb1e13a516e146` |
| OCTAVO | `f082e70f343b84e9c3e1979bc5f086f1f0eece4a` |
| FOLIO | `a478972b7331df21e62869e2b3646e54d9085efc` |
| constantterm/gln | `9924a353b78b2920c20fdf585ae0e302d6206451` |

[Volume II](../tensor/problem-book.html) and [Volume III](../tensor/tensor-methods.html) add 200 lessons, 200 concept articles and 20 assessed workshops. The [short path](../tensor/tensor-path.html) reuses 28 lessons across the three volumes. The [instructor guide](../tensor/instructor.html#diagnostic) has ten placement prompts and two suggested lessons per answer. The [curriculum review](../tensor/curriculum-review.md) records the six teaching lenses and remaining questions.

The 49 foundation pages previously scored at the threshold received a second illustrated example and a separate explanation. The 300 current [editorial scorecards](../tensor/lesson-scores.json) range from 25 to 30 out of 32. Each meets the 24-point minimum, both required three-point minima and the reviewed-file check. Classroom results would require separate evidence.

### Authoring and numerical checks

Commands run from `C:/src/RADIX/projects/tensor` on Windows with Python 3.12 and the locally installed FOLIO browser dependencies.

```powershell
py -3.12 count_points.py 5 7
py -3.12 count_points.py 2
py -3.12 count_points.py 9
py -3.12 count_points.py 5 7 13 17 29
py -3.12 check_lessons.py
py -3.12 check_study.py
py -3.12 verify_examples.py
node check_tensor_labs.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
py -3.12 package_course.py
```

- The two invalid inputs each exited with code 2. The recovery run gave completed counts 8, 8, 8, 16, 40 and traces −2, 0, 6, 2, −10.
- All 300 lessons and 300 example checks passed. The study check followed 5,277 local links across 337 pages, confirmed all 300 concept targets, checked the 49 expanded pages, 407 illustrations in Volumes II and III and all 28 short-path steps.
- The six new experiments passed 258 state checks across 360 and 1250 pixels, keyboard reset and script-free starting diagrams. Standalone browser checks covered the new lessons at 390 and 1250, the expanded examples at 356 and 1230, and all 100 foundation pages at 356 with 100% and 115% text. An overlap in the weight comparison was corrected before the final pass.
- The extracted offline ZIP worked in an offline browser. Checked the 300 directory entries, ten disclosure answers and 20 lesson links, a changing cube unfolding, a search for 300, the final answer and a concept destination. Checked 28 sample lesson prints and the ten answers in the printed instructor guide. The generated ZIP contains 343 files. The observed SHA-256 is `69fdb1b8304eb405238dd58e531e1baa146ba6ba37f7b943af5925b5ff0ea541`.

### FOLIO and OCTAVO

The full capture command below can regenerate the snapshots. During review, the optional source filename arguments were also used to recapture just the six experiments and later the 49 revised pages. The local export environment provided Beautiful Soup, markdownify and Pillow. The Windows font and browser paths are local build inputs.

```powershell
node capture_folio_snapshot.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-figures
py -3.12 export_folio.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json --fonts C:/Windows/Fonts --figures C:/src/OCTAVO/.local/tensor-figures
py -3.12 check_publication.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json
py -3.12 C:/src/OCTAVO/.local/preview_tensor.py --folio C:/src/FOLIO --drive-root C:/src/OCTAVO/.local/tensor-drive --check
```

The local preflight adapter is an untracked OCTAVO utility. The retained producer check is `check_publication.py`. The staged `catalog/tensor/reading.json` has SHA-256 `719d444641b3876db9945acc7315480f5d5f964b86dc79282b295b187992ee9a` and retains all 211 previous work IDs. Its 632 works consist of 300 lessons, 300 concepts and 32 ordered routes. The 2,476 verified asset bindings cover 632 illustrated HTML editions, 632 text editions, 332 covers, 332 thumbnails and 548 PNG figures.

From `C:/src/FOLIO`, `npm.cmd test` passed 119 tests and `py -3.12 -m unittest test_drive_markdown` passed six. The two browser regressions in `tests/browser/portable-lesson.spec.cjs` passed using `node node_modules/@playwright/test/cli.js test --config C:/src/OCTAVO/.local/tensor-ii/pw.config.cjs --reporter=line` against the local preview with Edge. The standard fixture command is `npm.cmd run test:browser -- portable-lesson.spec.cjs` with the fixture port available.

Local browser probes loaded all 632 portable editions at 356 pixels with scripts disabled, 356 with scripts enabled and 1220 in two columns. All 1,896 loads completed without reported layout findings. The checks followed native lists and related links for all 32 routes, manually checked three steps and resumed the fourth after reload. On a 390 × 845 simulated script-free phone the long checklist left 725 pixels for the full-screen reading frame. The static rendition exposes the starting diagram, text and worked solutions. Interactive controls require the script-enabled browser.

### Scope and remaining evidence

The first definitions and statements in the two local December preprints were checked against the readings. The two PDF fingerprints were `532b755b3da3966c6bcca40d8fc0ecbace19c87170c0ee0eb41456185f763a68` and `d400b721522aebdc2983d95606d46dbabc8948c830ad9e5718b8d01ff70caa02`. The source of `Fermion.sum_levelTerm` was read at the gln pin above. The example checks do not certify general proofs. Independent specialist review, a Lean build and axiom report, measured classroom timing and student transfer remain open. Physical Android testing, a mounted Drive readback and any remote publication are also pending. No Drive upload or app release was performed.

## Volume IV and the proof path · 2026-12-31 UTC

The local bases were RADIX `cb6f98befcb150b4ae94f54240eb1e13a516e146`, OCTAVO `f082e70f343b84e9c3e1979bc5f086f1f0eece4a`, FOLIO `a478972b7331df21e62869e2b3646e54d9085efc` and gln `9924a353b78b2920c20fdf585ae0e302d6206451`. These identify the bases of the working copies. No new commit or remote release was made.

[Volume IV](../tensor/proof-book.html) adds lessons 301–400, ten workshops, 100 worked refreshers and 15 experiments. The [proof path](../tensor/proof-path.html) selects 16 lessons in four stages. The [role review](../tensor/curriculum-review.md) records the lesson revisions and questions for a classroom trial. The 100 new editorial ratings average 29.01 out of 32, with a range of 26–31. Eleven lessons received a further round of examples and rescoring. All 400 clear the 24-point minimum with the required purpose and correctness scores.

### Local checks

Commands ran from `C:/src/RADIX/projects/tensor`. The Python environment included the export packages, ReportLab for the handout, pypdf and PyMuPDF for local print inspection. Browser commands used FOLIO's Playwright installation and local Edge.

```powershell
py -3.12 proof_handout.py --fonts C:/Windows/Fonts
py -3.12 check_lessons.py
py -3.12 check_study.py
py -3.12 verify_examples.py
node check_tensor_labs.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
node check_study_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
py -3.12 package_course.py
```

- Checked 400 lesson fingerprints and scorecards, 449 pages, 7,217 local links, 400 concepts and 622 labeled diagrams across Volumes II–IV. All 400 selected worked examples passed. The new checks independently count points and expand the product for the applicable primes through 127. Lesson 400 uses the [published product identity for 32.2.a.a](https://www.lmfdb.org/ModularForm/GL2/Q/holomorphic/32/2/a/a/) and the local normalizations as inputs. The proof covers primes congruent to 3 modulo 4. The computation at 5 checks the limit of the vanishing argument.
- Exercised 1,586 lab states across two widths, plus reset and static fallback. Followed the 28-lesson tensor path and 16-lesson proof path with scripts on and off. Crossed from 300 to 301, checked course progress, followed 100 concept links and their return links at 360 and 1250 pixels, opened the disclosures from the keyboard and checked diagram labels and math widths.
- Repeated the ZIP build with identical bytes. Extracted 456 files, opened the home page in an offline browser and checked the concept directory, placement answers, search, both final workshops, experiment controls and return from a concept. Inspected 22 sample lesson prints and the 12-page instructor print with ten placement answers. Rendered and inspected both pages of the [standalone workshop](../tensor/output/pdf/two-ways-to-get-zero.pdf), checked the embedded text and recomputed its results at 47 and 5.

### Reading editions

```powershell
node capture_folio_snapshot.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-figures
py -3.12 export_folio.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json --fonts C:/Windows/Fonts --figures C:/src/OCTAVO/.local/tensor-figures
py -3.12 check_publication.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json
node check_folio_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-drive/TENSOR C:/src/OCTAVO/catalog/tensor/reading.json
py -3.12 C:/src/OCTAVO/.local/preview_tensor.py --folio C:/src/FOLIO --drive-root C:/src/OCTAVO/.local/tensor-drive --check
```

After the full capture, the 11 revised source filenames were passed as additional arguments to the snapshot command. A final teaching pass introduced the two measurements side by side in 301 and clarified the roles of smoothness and trace in 392 and 394. The final capture appended the arguments `seven-columns.html is-the-curve-still-smooth.html the-first-zero.html`. Each pass was followed by another export. Compared the earlier and final catalog by work ID and ordered route links. All 632 existing IDs and the 32 previous lesson sequences survived. The 843 works now comprise 400 lessons, 400 concepts and 43 routes. Verified 3,335 asset bindings covering 843 portable HTML files, 843 Markdown files, 443 full covers, 443 thumbnails and 763 PNG illustrations.

The producer browser check exercises the staged HTML directly. The earlier six tensor experiments explain their static examples in the figure captions. Each of the 15 new experiments also provides a fixed result in text. Additional probes used the local OCTAVO preview adapter and scratch scripts outside the tracked distribution. The following commands used a running standalone preview on 8858 and the FOLIO preview on 8856.

```powershell
$iv = "C:/src/OCTAVO/.local/tensor-ii/volume4"
$env:PORT = "8856"
$env:FULL = "1"
node "$iv/hubs.cjs"
node "$iv/route-test.cjs"
node "$iv/bridge-folio.cjs"
node "$iv/audit-reader.cjs"
py -3.12 "$iv/verify-final.py"
git -C C:/src/RADIX diff --check
git -C C:/src/OCTAVO diff --check
git -C C:/src/FOLIO diff --check
```

The served-edition review covered 843 items in three modes, for 2,529 views without reported layout findings. After the final export the three revised lessons were retested in each mode. All 18 concept references from those lessons reached the intended cards through both the live phone interface and the simulated Android fallback. The modes were 356 pixels without scripts, 356 with scripts, and 1220 with scripts at 80% text size and two columns. Checked 38 course and concept guides at 360 and 1250 pixels in the standalone review, all 43 FOLIO checklists and related links, route progress through reload, full screen, concept navigation, the final experiment, a static worked answer and the text edition. Desktop, phone and simulated Android views loaded the final lesson's three text-edition figures and math. All three Git whitespace checks passed.

### Observed SHA-256 values

| File | Digest |
| --- | --- |
| curriculum.html | `cca28196848fdc5da2f09d392a034e9a1faec8c701803da129aa10b78a59ca1a` |
| lesson-scores.json | `9db0bbc3081af9133df19d138f66414d141ceacce82335645be355ec414acf3b` |
| study-routes.json | `e61e5c797b819853b34684f805afab3fd13986707118a5cbacdbd29c16fcd0ad` |
| TENSOR-400.zip | `eea4724cc9a9ed86558704c7ffedd5942aca28412cbd7b6aad2ac82fd57b3406` |
| two-ways-to-get-zero.pdf | `8585052e448dda24baf6758dd816bc6cbf641d56cb27739d4934f64bab75140d` |
| OCTAVO catalog/tensor/reading.json | `d56a57fead67e1b479fe707267f89f1f5150ed5cf7c5bd558f67fad0fdbc7b00` |

### Remaining evidence

Classroom timing and transfer, independent proof and preprint review, Lean compilation and axiom inspection remain open. The Android checks used browser simulation. A physical phone, verification against a mounted Google Drive destination and remote publication remain pending. The files and catalog are staged locally.

## Independent course home · 2027-01-01 UTC

The [standalone course](https://giodl73-repo.github.io/TENSOR/) picks up
after this edition with [lesson 401](https://giodl73-repo.github.io/TENSOR/five-breaks-the-pair.html).
The first four books and their validation paths remain here. The
[handoff record](../../context/waves/2026-12-08-portfolio-foundation/WAVE.md)
covers the two exact revisions, the original build, the hosted point count
and the catalog comparison. No stored progress or reader catalog was moved.
