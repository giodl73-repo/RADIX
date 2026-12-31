# TENSOR curriculum review

## Four volumes and two shorter paths

The [400-lesson course](curriculum.html) now gives a reader two ways to revisit its central examples. The [tensor path](tensor-path.html) goes from a price table to the tools for understanding tensor arguments. The [proof path](proof-path.html) starts with a point count and asks why a match with a modular form persists for an infinite set of primes. Use the [proof book](proof-book.html) for all ten new units, including the geometry and representation theory between the two ends of this argument.

| Review lens | What changed in Volume IV | How to test with a learner |
| --- | --- | --- |
| Visual Linear Algebra | Every lesson has two labeled figures. Fifteen also have controls, including [basic open sets](basic-open-windows.html) and [tensoring two rings](tensor-two-rings.html). Moving a crowded −1 label made a comparison readable at phone width. | Cover the second picture and have the learner draw the effect of changing the chosen input. |
| Algebra and Symmetry | [The product test](pair-of-projections.html) compares a missing pair with a hidden choice. [Reconstructing a map](maps-as-tensors-workshop.html) then asks what a change of basis can change. | Ask for two failures of a proposed product and identify the one that destroys uniqueness. |
| Problem Solving | Eleven lessons gained more concrete calculations. Each unit ends with a workshop and a scoring key. The [printable follow-up](output/pdf/two-ways-to-get-zero.pdf) changes the prime after [lesson 400](workshop-prove-the-prime-match.html). | Wait for a separate explanation of each zero. Ask which part breaks at five. |
| Abstraction and Connections | In [lesson 301](seven-columns.html) two students measure a point count and a coefficient separately. [Lesson 392](is-the-curve-still-smooth.html) explains the smoothness check. [Lesson 394](the-first-zero.html) returns to the definition of the trace before proving that it vanishes. The [longer route](proof-book.html) adds universal properties, fibers, gluing, series and representations. | Ask which parts of the long route the short proof actually uses. Have the learner name an additional question that needs another unit. |
| Mathematics and Evidence | The examples reproduce selected results and test the two zero calculations independently at the applicable primes through 127. The proof identifies the given product identity and states the congruence restriction. | Ask why a finite computation cannot settle the whole family. Require a separate justification for why there are infinitely many eligible primes. |
| Browser and Classroom | In 58 lessons the new refresher link was initially inside a closed explanation. The key link now appears before the reveal in all 100. Both paths work with scripts off, and browser checks cover the links, keyboard, progress and narrow displays. | Ask a reader on a physical phone to explain the first unfamiliar term, open its worked example and return to the original step. |

The [400 refreshers](index.html#concepts) pair definitions with examples and a route back. Add a card when a learner has a distinct question. The [rubric](lesson-rubric.md) covers eight dimensions. The latest 100 scorecards range from 26 to 31 out of 32, averaging 29.01. These are editorial self-assessments. Classroom timing, student transfer and independent specialist review remain open.

## Review of Volumes I–III

The [first 300 lessons](curriculum.html) prepare a reader with college algebra and linear algebra to work through examples and read a paper with guidance. At lesson 100 the reader has met tensor notation and geometric cost. An independent calculation still requires practice with dual spaces, rank bounds, changing scalars and approximation. The [28-lesson path](tensor-path.html) gives a concentrated introduction. [Lessons 201–260](tensor-methods.html) develop the methods in six units, followed by four units connecting them to other fields.

| Review lens | Change and evidence | Test with a learner |
| --- | --- | --- |
| Visual Linear Algebra | The 200 additions have labeled comparisons. The 49 foundation lessons initially at the threshold gained a second illustrated case with its own explanation. Six experiments let learners change inputs, basis units, a cut, a prime, a contraction order or an error tolerance. | Ask the learner to sketch the changed diagram before revealing it. |
| Algebra and Symmetry | The same tensor can be expressed in two bases. In the [three squares workshop](square-workshop.html) three operations on one action give different traces. | Have the learner identify the underlying space, its dimension and the mixed products that survive. |
| Problem Solving | Each new lesson separates the prediction, hint and worked solution. Twenty new workshops assign eight points each. A second pass added worked comparisons to 15 of the new lessons. | Give a fresh input and check the argument as well as the numerical answer. |
| Abstraction and Connections | [The Volume III comparison](teach-the-dictionary.html) links a curve, a modular product and a symmetric power. [The tensor defense](research-oral-exam.html) asks a different question about allowable approximations. | Ask what the examples have in common and which theorem supports each conclusion. |
| Mathematics and Evidence | The [example checks](verify_examples.py) pair a computation or counterexample with text in each of the 300 lessons. [Lesson 299](a-declaration-is-a-claim.html) distinguishes a declaration from its compilation and axiom audit. | Ask for a hypothesis whose removal would invalidate a proposed inference. Retain separate specialist review for advanced results. |
| Browser and Classroom | The [instructor guide](instructor.html) supplies placement prompts, workshops and a worksheet. Browser checks cover the short route, keyboard access, static diagrams and script-free navigation. | Observe a learner using the path on an actual phone, time a session, and note the first unexplained symbol. |

The [32-point rubric](lesson-rubric.md) measures editorial readiness. These scores are self-assessments of the material. Classroom outcomes and independent proof review are still open. The first three volumes introduced [300 refreshers](index.html#concepts). Retain 1,000 concepts as a possible long-term target. Add a card when a specific question calls for a definition, example and return link.

## Original review of the first volume

Applied the six [TENSOR roles](.roles/ROLE.md) to the local [100-lesson curriculum](curriculum.html) on RADIX base `cb6f98b`. This pass reviewed sequence and teaching readiness. It used the current browser lessons, concept index, and instructor materials as evidence.

| Role | Finding | Decision and check |
| --- | --- | --- |
| Visual Linear Algebra | The outline has many good objects but often leaves the graphic implicit. Frobenius and the shared-bit lesson already show what a usable visual can do. | Carry three examples forward: one elliptic curve, one integer precision tower, and one shared-index tensor. Require each new diagram to answer a student question and have a by-hand alternative. Check at least one diagram per milestone by having a learner explain a change without its animation. |
| Algebra and Symmetry | The second Euler-product title blurs the distinction between finite expansion and proof of the infinite identity. Students also need differentiation of a series before using the prime-power coefficients from the logarithmic derivative. | Keep the finite expansion as the entry lesson. Order the analytic block as convergence, the infinite Euler product, its logarithmic derivative, and then the prime-power staircase. In later units use the same “object, map, invariant” checklist for quotient maps, Hecke modifications, and representation correspondences. |
| Problem Solving | A checkpoint sentence gives the instructor a goal but does not provide an assessment. Counting lessons or concepts says little about whether a learner can transfer the calculation. | End each unit with an unworked input and a separate answer key. Start with the concrete checkpoint below. A student should explain their method, give the result, and say which theorem or assumption they used. |
| Abstraction and Connections | The proposed 25- and 75-lesson milestones end mid-unit. The arrival from the core route to geometric Langlands and arithmetic tensor geometry needs clearer branching. | Use milestones at 30, 50, 80, and 100. After the arithmetic and representation units, geometric Langlands and arithmetic tensor geometry become two advanced routes. Attach prerequisites to the route; the latter needs jets, completions, and tensors, and can be taught alongside geometric Langlands. |
| Mathematics and Evidence | The 1,000-concept target can reward splitting vocabulary or creating entries without a use in a lesson. Research titles also need clear evidence scope. | Use 1,000 as a planning target without a unit quota. Require a distinct learner question, example or counterexample, and a lesson backlink. Mark research work by what is established, illustrated, stated in a source, or still under review. A Lean source link does not by itself verify a proof. |
| Browser and Classroom | A 100-item page supports planning but is a poor default classroom sequence. The course has seven available lessons spread across the outline, while the short sessions already use a subset. | Add routes for a first class, a precision workshop, and a prime-wave seminar. Show available content directly and reserve the full list for planning. Before calling a milestone teachable, check keyboard controls and printable exercises and observe one learner using the route. |

### First checkpoint exercise

Give students the good-prime trace a₅ = −2 and determinant 5, with no extension-field count supplied. Ask them to find the third-extension count and identify what is being raised to the third power.

**Answer.** The two Frobenius eigenvalues α and β have sum −2 and product 5. Thus α³+β³ = (α+β)³−3αβ(α+β) = −8+30 = 22. The point count over F₁₂₅ is 125+1−22 = 104. The eigenvalues are cubed; the trace of their third powers is a new sum.

### What would close the original review

- The revised sequence and teaching routes can be checked in the browser today.
- The next build should complete one assessed unit before increasing the reference count. For the primes unit, start with a hand expansion, introduce the logarithmic derivative at the prime-power transition, and finish with interpretation of an unseen truncated plot.
- Classroom timing, learner transfer, keyboard and print rehearsal, and research-proof readiness require separate evidence. This review does not establish them.
