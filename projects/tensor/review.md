# TENSOR review of the first six lessons

This record preserves the original review. See the [three-volume review](curriculum-review.md) for the current coverage, checks and open questions.

Reviewed the local TENSOR course against RADIX base `cb6f98b`, including six browser lessons, the 100-concept index, and the current acceptance record. This was an editorial and source review. Classroom observations and theorem-level validation remain pending.

| Material | What the existing lesson makes teachable | Next edit and check |
| --- | --- | --- |
| One curve over several fields | A reader can reduce an expression in the coordinate ring and reproduce the counts at 5 and 7. | Draw the maps from the integral coordinate ring to the real and finite-field models. In a print exercise, give a new polynomial and have students explain which relation they used to reduce it. |
| Two routes to one Euler factor | Matching one trace with one coefficient makes the modularity statement tangible. | Define q = exp(2πiz) in a short modular-form primer and show the weight-two transformation rule on z ↦ z+1 and z ↦ −1/z when applicable to the group. For the level-32 example, use translation and a transformation in Γ₀(32), and identify any full-group example separately. Ask where the coefficient at a prime comes from on each side. |
| Frobenius counts by fixing points | The orbit and root diagrams give two independent routes to 32 and 64. | Add a third-extension exercise using α³+β³ = aₚ³−3paₚ, with a checked count or derivation and an explanation of why the square-root circle is drawn at a different scale for each prime. |
| Waves in the primes | The log axis and changing zero count expose the difference between a jump and a finite sum. | Precede the plot with a guided Euler-product expansion. Add an optional single-pair overlay and a table of phase, amplitude, and jump values. Verify that first-time readers can explain why prime powers appear and why the plotted curve is a truncation. |
| Jet filtrations for integers | The residue slider and two Hensel steps show how one digit of precision is acquired. | Add a side-by-side Taylor and p-adic worksheet, including a carry and an example with derivative zero modulo p. Before the Witt material, introduce ordinary jets, p-derivations, and Witt coordinates as distinct constructions with their own examples and sources. |
| Where does a shared bit live? | The coefficient slices and movable triangle answer what changes when a tensor is placed. | Add a short bridge from a matrix to a three-factor tensor. Work a rank-one case and a two-term case before discussing separate local maps. Keep the model's cost and the preprint's approximation theorem attached to their respective hypotheses. |
| Concept index | All 100 terms are findable, with brief explanations and anchors. | Add “before this” and “try this next” links for the concepts blocking the first guides. Prioritize representation, Frobenius polynomial, prime-power filtration, local parameter, and Hecke modification. Check a learner can return to the lesson after a refresher. |
| Langlands, shtukas, and arithmetic tensor geometry | The course supplies vocabulary and sources. | Build guided local examples in order. Add a full graph of a bundle modification and Frobenius pullback before asking readers to interpret a shtuka. Maintain a separate review record for each preprint or Lean claim, with exact hypotheses and linked evidence. |

## First fixes applied

- The course home now opens a browser instructor guide with two runnable sessions, a printable exercise set, and the planned guide sequence.
- The local README’s role link points to the TENSOR panel. The panel describes six responsibilities and records their teaching references.
- The browser instructor guide gives a specific diagnostic for the four recurring confusions: coefficient versus point count, eigenvalue versus reciprocal zero, quotient versus ideal, and shared versus independent indices.

## Checks still needed

- Run a first session with a learner who knows quotient rings and matrices. Record which concept links they needed and which calculations they could finish without narration.
- Replay the interactive lessons with a keyboard and print a worksheet through a regular browser. Headless checks have covered selected controls and link resolution.
- Review the analytic and research claims against their source sections. The course’s tested small examples establish their own outputs.
