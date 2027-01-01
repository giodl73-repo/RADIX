# TENSOR

**TENSOR now has [its own repository](https://github.com/giodl73-repo/TENSOR).**
[Open all 1,000 lessons](https://giodl73-repo.github.io/TENSOR/) or
[download the offline course](https://giodl73-repo.github.io/TENSOR/TENSOR-1000.zip).
For the first new problem after this edition, [start at lesson 401](https://giodl73-repo.github.io/TENSOR/five-breaks-the-pair.html).
Progress is stored per browser origin. Keep this copy if you want to consult
its original checkmarks.

## RADIX edition

This directory retains the first four books from [PR 20](https://github.com/giodl73-repo/RADIX/pull/20).
The following instructions reproduce that 400-lesson edition. Send course
corrections and new lessons to the standalone repository.

[Open the browser course](index.html) for [400 illustrated lessons](curriculum.html) and [400 concept refreshers](index.html#concepts). To try the course locally from the RADIX root, run `python -m http.server 8858 --bind 127.0.0.1 --directory projects/tensor` and visit [the course home](http://127.0.0.1:8858/). Each lesson can also be opened directly. Use a consistent browser address to keep the guide checkmarks together. FOLIO stores its own progress for each route.

For a portable copy, run `python projects/tensor/package_course.py` from the RADIX root. Extract the resulting `projects/tensor/TENSOR-400.zip` and open `TENSOR/index.html`. The lessons, art, exercises and guides work offline. Follow the external reading links when you are online.

TENSOR starts from rings, fields and linear algebra at the level of Artin’s *Algebra*. In [First Class](index.html#routes) you count points on a curve, predict a modular coefficient and then use the shared polynomial to predict a new count. For a different starting point, try the [ten placement questions with worked answers](instructor.html#diagnostic).

| Book | What you learn to do |
| --- | --- |
| [I · Foundations, 1–100](curriculum.html#volume-1) | Read a curve as an equation and a ring, measure precision at a prime, and follow the first examples of Langlands and arithmetic tensor geometry. |
| [II · Problem book, 101–200](problem-book.html) | Change a hypothesis or an input. Test a trace, certify a rank, lift a solution, build a shtuka on a line and defend a claim from a paper. |
| [III · Tensor methods, 201–300](tensor-methods.html) | Use bases and duals, tensor over rings, compute symmetry types, compare contractions and study approximation and rank geometry. Apply these tools to homology, gluing, arithmetic and the local Langlands dictionary. |
| [IV · Proof book, 301–400](proof-book.html) | Prove why a pattern persists. Use prime ideals, universal properties, fibers and gluing to study geometry, then use series, characters and determinants to compare a curve with a modular form. |

## Prove a local match

[Lesson 301](seven-columns.html) starts with a puzzle. Keep the column at zero aside. At seven, each pair of opposite inputs has two dots in total. What happens at five? The [16-lesson proof path](proof-path.html) turns that puzzle into an argument for infinitely many primes. On one sheet, pair the inputs to the curve. On another, find the exponents that can occur in a modular form. Put the two answers together in [workshop 400](workshop-prove-the-prime-match.html).

For a class, try [ten workshops](instructor.html#proof-workshops) or print [Two ways to get zero](output/pdf/two-ways-to-get-zero.pdf). Give the learner the first page, with the fresh prime 47. The second page has the worked key. The argument uses a supplied product identity and proves equality of the two local factors for primes congruent to 3 modulo 4. It leaves open how to prove agreement at all good primes.

## Study tensors first

The [28-lesson tensor path](tensor-path.html) crosses the first three books in seven stages. Begin with a price table. Explain why two inputs can become a single linear problem, how to show one product cannot suffice and what changes when the factors have locations. For sustained practice, work through lessons [201–260](tensor-methods.html) in order.

Try these six tensor experiments. [Scale the inputs](expand-two-inputs.html), [unfold a cube](flatten-the-cube.html), [change a basis](one-vector-two-lists.html), [compare three kinds of square](square-workshop.html), [change the contraction order](contract-in-order.html) and [drive the approximation error down](no-closest-tensor.html). Each page also gives a fixed example and a worked exercise.

The [instructor guide](instructor.html#volume-workshops) suggests three sessions. The [Volume III workshop](teach-the-dictionary.html) asks learners to teach a fresh numerical comparison and name the theorem it uses. These tasks prepare students for guided reading. Independent proof work on the research papers still calls for deeper study of the relevant geometry, analysis and representation theory.

See the [teaching roadmap](roadmap.md) for the sequence from primes and zeta zeros to shtukas, Langlands, and arithmetic tensor geometry.

## Run the example

From the RADIX root, run `python projects/tensor/count_points.py 5 7` with Python 3. The program prints 8 points and trace −2 at 5, and 8 points and trace 0 at 7. Run it with `2` to see why this model requires an odd prime, then return to the original command.

## Teach the illustrated lessons

Open [Waves in the primes](zeta-waves.html) to build a prime-power staircase and add oscillations from zeta zeros.

Open [Two routes to one Euler factor](euler-factor.html) for an interactive point grid, a matching modular coefficient, and a 15-minute teaching plan.

Open [Where does a shared bit live?](shared-bit.html) in a browser. The interactive diagram, coefficient tables, and 20-minute lesson plan are self-contained.

Open [Frobenius counts by fixing points](frobenius.html) to compare orbit diagrams, eigenvalues, and independently enumerated extension-field counts.

## Research reading

For the next step, read the introductions to OpenAI’s [Arithmetic tensor geometry](https://github.com/openai/math/tree/main/preprints/Arithmetic-tensor-geometry-December-11-2026) and [Simultaneous adelic comparison and arithmetic tensor geometry](https://github.com/openai/math/tree/main/preprints/Simultaneous-adelic-comparison-and-arithmetic-tensor-geometry-December-14-2026). Trace how each paper defines a placed tensor, its geometric cost, and the comparison across completions of a number field. Tokuhiro Eto’s [survey](https://arxiv.org/abs/2612.39031) gives a second exposition.

[Lessons 191–200](place-the-label.html) lead from one placed label to [an oral defense of a tensor bound](research-oral-exam.html). For the Lean dossier, start with the [pinned gln comparator](https://github.com/constantterm/gln/blob/9924a353b/comparator.json) and [read a declaration closely](a-declaration-is-a-claim.html). Record compiler and axiom checks separately from reading the source.

[License](../../LICENSE.md) · [Acceptance](../acceptance/tensor.md) · [Lesson production and score gate](lesson-production.md) · [Lesson rubric](lesson-rubric.md) · [TENSOR review roles](.roles/ROLE.md) · [Current material review](review.md) · [Curriculum role review](curriculum-review.md) · [Instructor guide](instructor.html)
