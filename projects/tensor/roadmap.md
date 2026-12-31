# TENSOR teaching roadmap

**How can the same arithmetic information appear as point counts, eigenvalues, Fourier coefficients, or zeros?** Start with rings, fields, and linear algebra at Artin’s level. Give every new object a small example before naming its general form.

~~~mermaid
flowchart TD
    A["Artin-level algebra"]
    A --> B["Prime powers and the Euler product"]
    B --> C["Zeta zeros and oscillations"]
    A --> D["One curve over several fields"]
    C --> E["Frobenius and zeta functions over finite fields"]
    D --> E
    E --> F["Elliptic curves, modular forms, and L-functions"]
    F --> G["Automorphic and Galois representations"]
    E --> H["Curves over finite fields and their function fields"]
    G --> I["Hecke modifications, shtukas, and function-field Langlands"]
    H --> I
    I --> J["Geometric Langlands and the Hitchin system"]
    A --> K["Tensor products and placed shared indices"]
    F --> L["Tensor products of representations and local factors"]
    K --> L
    K --> P["Duals, base change, symmetry and exterior powers"]
    P --> Q["Networks, approximation and rank geometry"]
    P --> R["Kernels, homology and gluing"]
    R --> I
    L --> S["Teach a local comparison"]
    S --> T["Prove the match for primes congruent to 3 modulo 4"]
    D --> U["Pair opposite inputs"]
    U --> T
    B --> V["Track allowed exponents in a product"]
    V --> T
    Q --> M
    K --> M["Arithmetic tensor geometry and adelic comparison"]
    H --> M
    G --> N["gln claim dossier"]
    M --> O["Preprint claim dossier"]
~~~

## The unifying theory

**Langlands is the organizing theory for the arithmetic and symmetry story.** Its central move is to compare representations from arithmetic with representations from harmonic analysis. At good places, the correspondence predicts that the two give the same local spectral data. In cases where the correspondence is known, that agreement lets a result on one side inform the other.

Our running example makes this concrete. At the prime 5 the curve gives eight points, so its Frobenius trace is −2. The associated modular form also has coefficient −2 at q⁵. With determinant 5 the local Euler polynomial is 1 + 2T + 5T². Students can reconstruct this polynomial from the curve count and compare it with the one from the modular form. That is the pattern to carry forward.

| Thread | What it contributes to the story |
| --- | --- |
| Euler products and zeta zeros | Assemble data from individual primes into a global function. The explicit formula reads oscillations in prime-power counts from the zeros of that function. This is the model for asking spectral questions about wider families of L-functions. |
| Curves, Frobenius, and modular forms | Provide a worked case in which point counts and Fourier coefficients yield the same local factor. |
| Shtukas | Provide geometric spaces whose cohomology helps realize the correspondence over function fields. |
| Geometric Langlands and Hitchin systems | Give the roadmap a geometric branch organized around Hecke operations, bundles, local systems, and, in the Hitchin system, spectral curves and Lagrangian fibers. |
| Arithmetic tensor geometry | Supplies a separate local-to-global research program. Its examples compare geometric and arithmetic measurements on placed tensors. A connection to a particular Langlands or L-function claim needs a precise statement and evidence. |

The course’s recurring question is **what data can travel between two descriptions, and what theorem justifies the trip?** The modularity example answers it through agreement of local factors. The explicit formula answers it through an identity linking zeros and prime powers. Keeping those mechanisms visible makes the unity something students can demonstrate.

## The core sequence

| Lesson | What students do | Graphic to build | What they can explain afterward |
| --- | --- | --- | --- |
| 1. From primes to an Euler product | Expand the finite product for primes 2, 3, and 5. Say which integers occur and why each occurs once. Introduce the infinite product for ζ(s) where Re(s) > 1. | A factorization tree that highlights the term selected from each geometric series. | How unique factorization relates a sum over integers to a product over primes. |
| 2. What zeta zeros have to do with primes | Plot the staircase ψ(x) − x and compare it with a curve built from a few conjugate pairs of zeros. Use log x on the horizontal axis and label where the sum is truncated and where the staircase jumps. | [Interactive plot](zeta-waves.html) showing the staircase residual and successive sums over zero pairs. | Why the zeros encode oscillations in weighted prime-power counts. |
| 3. One curve over several fields | Evaluate the coordinate ring at a point, change the field, and count points modulo 5 and 7. [Worked lesson](one-curve.html) | Three views of the same equation, with the integral model at the junction. | How a polynomial equation becomes a ring, then yields points over several fields. |
| 4. Frobenius as a counting machine | Treat the points over a finite extension as fixed points of a power of Frobenius. Use the two roots of T² − aₚT + p to compute the point count over the quadratic extension. Introduce the zeta function of the curve as a generating function for all extension counts. | [Interactive orbit and eigenvalue diagrams](frobenius.html), with the root magnitudes marked. | How eigenvalues encode a sequence of point counts, and why this gives a useful finite-field analogue of the zeta-zero story. |
| 5. From elliptic curves to modular forms | Match a₅ and a₇ from the curve with coefficients of its modular form. Form the Euler factor from the shared local polynomial. Then meet modular forms as functions transforming under a group action. | [Two interactive routes](euler-factor.html), joined at the common local factor. | What modularity matches, and how local factors provide a common language. |
| 6. The Langlands dictionary | Work a matrix example of a representation. Compare Frobenius conjugacy data and Hecke eigenvalues at an unramified place. Meet completions and adeles as a way to keep track of places together. | A two-sided diagram matching one local polynomial at a time. | The distinction between Galois and automorphic representations and what a correspondence preserves. |
| 7. From integers to functions on a curve | Compare primes of the integers with closed points of a curve over a finite field, using irreducible polynomials as the affine-line example. Work with one local parameter and a lattice over its power-series ring. | A side-by-side place map and a zoom into a single closed point. | Why the function-field setting gives arithmetic an actual base curve on which geometry can happen. |
| 8. Hecke modifications and shtukas | Replace the lattice k[[t]] with t k[[t]] inside k((t)). Observe that they agree after inverting t. Then draw the move from a bundle to its Frobenius pullback through modifications at marked points, called legs. | A bundle strip with marked points and a separate Frobenius arrow. | What a local modification changes, what shtuka data adds, and why cohomology of spaces of shtukas enters proofs over function fields. |
| 9. Geometric Langlands and Lagrangian fibers | Read a two-by-two matrix’s characteristic polynomial as a first model for a Higgs field’s spectral curve. Explain where the Hitchin map sends a Higgs bundle. Introduce the idea of a half-dimensional fiber on which the symplectic form vanishes. | A base with several fibers and a second panel showing the sheets of a spectral curve. | How Lagrangians enter through a symplectic integrable system, and how this geometric question differs from counting primes. |

## Two places where “waves” and “spectra” mean something precise

The prime-power staircase is ψ(x) = Σ log p over pᵏ ≤ x, with p prime and k ≥ 1. In Riemann’s explicit formula a nontrivial zero ρ contributes a term proportional to x^ρ/ρ. For ρ = β + iγ, the factor x^ρ equals x^β exp(iγ log x). Pairing conjugate zeros gives real oscillations, with angular frequency γ in log x. The full formula includes the main term, other corrections, and a specified summation convention. A finite plot is a demonstration of where the oscillations come from. [Explicit formula and numerical context](https://maths-people.anu.edu.au/brent/pd/Brent-CARMA21.pdf#page=29)

The natural numbers enter ζ(s) as terms n⁻ˢ. The Euler product reorganizes those terms by primes. The zeros are complex inputs where the continued function vanishes, and their relation to primes runs through the explicit formula. A later discussion can introduce Hilbert–Pólya as the idea of looking for a self-adjoint operator whose eigenvalues would supply the ordinates of the zeros, with its status made explicit.

## Arithmetic precision

[Jet filtrations for integers](integer-jets.html) shows how the ideals pⁿℤ measure congruence, how lifting a polynomial solution adds one digit, and how this differs from the local, weight, and jet-level filtrations in gln.

## Two routes to the research

| Route | Starting exercise | Research endpoint |
| --- | --- | --- |
| **Tensors and arithmetic tensor geometry** | Begin with [Where does a shared bit live?](shared-bit.html). Compare scalar extension, tensor products of representations, and the paper’s placed tensors in separate worked examples. After teaching completions, compare real size with divisibility by a power of a prime. | Read §1.1 of the December preprint, then follow its passage from weighted wire length to simultaneous approximations. Write a claim record that identifies the hypotheses, the conclusion, and the parts we have independently checked. |
| **Langlands and the Lean repository** | Start from the shared good-prime Euler factor and the finite-field/function-field distinction. Use the [pinned comparator](https://github.com/constantterm/gln/blob/9924a353b/comparator.json) to select one exact Lean declaration. | Compare the formal statement to a literature statement. Trace hypotheses and transitive axioms, and record what the pinned toolchain actually checks. Keep separate evidence for results over function fields, results over number fields, and claims in the December papers. |

### References for the advanced lessons

- Vincent Lafforgue gives the role of shtukas and the theorem scope over function fields, including Drinfeld for GL₂ and Laurent Lafforgue for GLₙ. [ICM survey](https://arxiv.org/abs/1803.03791)
- Scholze’s lectures introduce shtuka data and the local lattice model. [Lecture notes](https://math.bu.edu/people/jsweinst/Math274/ScholzeLectures.pdf#page=5)
- Pavel Etingof’s Hitchin-system notes give the precise generic Lagrangian-fibration statement. [Section 6](https://www.bimsa.cn/bmpsw/pdfs/Courses/Etingof/hitchinlectures.pdf#page=26)
- The two December preprints introduce the placed-tensor cost and the adelic comparison problem. [Arithmetic tensor geometry](https://github.com/openai/math/tree/main/preprints/Arithmetic-tensor-geometry-December-11-2026) · [Simultaneous adelic comparison](https://github.com/openai/math/tree/main/preprints/Simultaneous-adelic-comparison-and-arithmetic-tensor-geometry-December-14-2026)

**Illustrated lesson.** [Waves in the primes](zeta-waves.html) builds the staircase directly from prime powers and lets students add conjugate pairs of zeros.

## How to teach the four volumes

The [complete curriculum](curriculum.html) contains 40 ten-lesson units. Start with the [ten placement questions](instructor.html#diagnostic) or teach the [three-session sequence](instructor.html#volume-workshops). The [28-lesson tensor path](tensor-path.html) uses selected lessons from the first three volumes. The [proof path](proof-path.html) picks up the last question from Volume III and develops it in four stages.

| Starting question | Foundations | Problem book | Tensor methods | Evidence of understanding |
| --- | --- | --- | --- | --- |
| Why is a price table a tensor problem? | [91 · Read a slice](tensor-slices.html) | [111 · Scale the inputs](expand-two-inputs.html) and [112 · Linearize](linearize-the-table.html) | [204 · Map or form?](map-or-form.html) | Change basis and explain what stays fixed. Show why one table needs two products. |
| Can two terms be arbitrarily close without being enough? | [93 · Apply a map](tensor-maps.html) | [118 · Certify a rank](rank-three-from-two-slices.html) | [248 · Shrink the error](no-closest-tensor.html) and [256 · Take a tangent](secant-to-tangent.html) | Give the exact rank and explain why the infimum error can still be zero. |
| Which information disappears when we change rings? | [23 · Extend scalars](extension-of-scalars.html) and [53 · Take jets](integer-jets.html) | [122 · A double point](nilpotent-at-zero.html) and [140 · Compare jets](jet-diagnostic.html) | [219 · Lose an injection](flatness-test.html) and [269 · Find the kernel](tor-finds-the-kernel.html) | State the ring and the map before deciding what survives. |
| Can local descriptions come from one object? | [75 · Glue a bundle](bundle-gluing.html) | [179 · Build a shtuka](two-leg-shtuka.html) | [274 · Detect a cycle](edge-data-no-potential.html) and [280 · Test consistency](local-global-workshop.html) | Identify the compatibility condition in each model and explain the extra role of Frobenius. |
| Why can two different squares give different traces? | [47 · Compare local factors](euler-factor.html) | [105 · Square an action](trace-of-a-square.html) | [230 · Sort the mixed terms](square-workshop.html) and [300 · Teach the match](teach-the-dictionary.html) | Recover the count over the quadratic extension and distinguish it from a coefficient in the reciprocal series. |
| What has a paper actually established? | [94 · Price a wire](wire-product-cost.html) | [200 · Defend a bound](research-oral-exam.html) | [298 · Local versus global](local-rule-global-question.html) and [299 · Audit a declaration](a-declaration-is-a-claim.html) | Separate a construction, a lower bound, an observed match and a verified proof. Give the hypotheses for the claim you use. |

Read [Volume I](curriculum.html#volume-1) for vocabulary and orientation. In [Volume II](problem-book.html), hide the comparison, change an input and defend the result. In [Volume III](tensor-methods.html), spend lessons 201–260 on tensor methods and 261–300 on their connections to homology, gluing, reciprocity and local parameters. Use the [review](curriculum-review.md) and [score gate](lesson-production.md) when revising a lesson.

## From a calculation to a proof

[Volume IV](proof-book.html) starts with a result the reader already knows from counting. At seven, the elliptic curve and the modular form both give zero. What could a student say to a skeptic who thinks that was luck? The [16-lesson proof path](proof-path.html) goes straight to an argument. The full sequence takes several detours to practice the same habits in other fields.

| Lessons | Question to put to the class | What to listen for |
| --- | --- | --- |
| [301–310 · Proof by pairing](seven-columns.html) | Why can the same pairing work at seven and fail at five? | The reader separates the rule pairing the inputs from the rule fixing each pair’s total. |
| [311–320 · Commutative algebra](prime-ideal-test.html) | How can a point fail to be closed? | The quotient by a prime is a domain. A larger proper ideal obstructs maximality. |
| [321–330 · Universal properties](arrows-have-types.html) | Can two different lists of coordinates encode the same map? | Check both existence and uniqueness of a factorization. Try [reconstructing a map from a tensor](maps-as-tensors-workshop.html). |
| [331–340 · Affine geometry](pull-a-prime-back.html) | When two roots collide, what does a list of points lose? | Give the tensor product over the base and compare vector space dimension with the number of distinct roots. |
| [341–350 · Gluing](a-map-that-forgets.html) | Why can each chart look fine while a global repair fails? | Write down the overlap equation and find the term the allowed corrections cannot remove. |
| [351–360 · Series](the-last-missing-term.html) | How much of an infinite calculation do we need? | Give a cutoff for an exact coefficient and a tail bound for a numerical estimate. |
| [361–370 · Quadratic characters](count-the-square-columns.html) | Why does an odd cubic help in counting points? | Pair opposite inputs, account for zeros and identify exactly where the sign of −1 enters. |
| [371–380 · Finite representations](average-one-orbit.html) | Where does the sign representation occur? | Locate a line in a tensor square, compute the action and explain the role of symmetry. |
| [381–390 · Determinants](compress-a-matrix-square.html) | Which sequence is the local polynomial predicting? | Distinguish the trace of a power from a coefficient of the reciprocal polynomial. |
| [391–400 · Arithmetic geometry](why-the-primes-keep-coming.html) | Why do the two local factors agree for every prime congruent to 3 modulo 4? | Prove each vanishing independently, identify the supplied newform identity and explain why five does not refute the match. |

Use the [teaching notes](instructor.html#proof-workshops) for each unit. Have a learner try [workshop 400](workshop-prove-the-prime-match.html) at 43, then hand out [page one of the printable workshop](output/pdf/two-ways-to-get-zero.pdf) at 47. Hold back page two until they have explained the count and the product separately. A learner who gets both numbers right should also be able to say why this proof leaves the other odd primes untreated.

## Where more study would help

Students who can handle the workshops can begin guided reading. Choose further work according to the argument a reader wants to follow. For rank geometry, develop proofs about projective varieties and their defining ideals. For the geometry of shtukas, study schemes, sheaves and cohomology beyond the worked curve and graph models. For the analytic side of Langlands, develop complex analysis, harmonic analysis and representations of local groups. For the tensor preprints, keep a record of norms, places, allowed local maps, asymptotic quantifiers and exact source statements. Test a claim on a new example before enlarging the glossary.
