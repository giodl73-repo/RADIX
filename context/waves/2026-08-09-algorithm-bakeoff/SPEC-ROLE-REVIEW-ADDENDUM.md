# Semi-Atomic and Squareword Review Addendum

Date: 2026-08-09

Artifacts reviewed: `docs/SEMI-ATOMIC-OPERATIONS.md`,
`docs/SQUAREWORDS.md`, and `specs/SQUAREWORD-OPERATORS.md`, plus the amended
roadmap and atomicity specification.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | `B^16`, two-lane, complex, and base-4 interpretations are explicitly typed and not silently mixed. |
| Information Theory Auditor | pass | Eight Squarebits are stated as exactly 16 bits under every interpretation. |
| Computer Architecture Realist | finding closed | Per-cell atomicity was at risk of implying whole-word atomicity; the boundary and ordinary atomic 16-bit control are now explicit. |
| Experimental Methodologist | pass | The catalog classifies local, packed, wide, ordered, and transactional cases and prioritizes discriminating experiments. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-002 still owns the systematic primary-source matrix; the catalog cites only orientation sources and makes no novelty claim. |
| Reliability Steward | pass | ABA wrap, torn multi-cell state, retries, reclamation, faults, and progress properties remain visible. |
| Algorithm Researcher | pass | Complex arithmetic is framed as a benchmark candidate with packed and SIMD controls, not a geometric conclusion. |
| ISA & Compiler Designer | pass | Guarded exchange, word-width boundaries, lowering, and memory ordering remain separate contracts. |
| Notation & Semantics Editor | pass | “Semi-atomic” is labeled informal; geometric `SWAP`, guarded `XCHG`, complex rotation, and scalar radix have distinct meanings. |
| Benchmark Numeracy Checker | pass | Unlike atomic widths and representations cannot be collapsed into one count. |
| Research Integrity & Provenance | pass | Established concurrency mechanisms are acknowledged and physical advantage remains unclaimed. |
| Research Panel | pass | The expanded taxonomy narrows the plausible Squarebit advantage to local guarded transitions and implementation cost. |

## Squareword operator finding

The proposed complement-plus-carry operation is admitted as a word-level
operator family: `NEG.X`, `NEG.Y`, `ADD.X`, `ADD.Y`, `ADC.X`, `ADC.Y`, and
parallel `ADD.XY`. Review required three boundaries now present in the spec:

- carry travels toward increasing cell index, independent of drawing layout;
- product-lane carry never silently becomes scalar base-4 carry;
- an operator is not atomic or physically native unless those additional
  contracts and costs are demonstrated.

General `CMUL` and `CMAC` are admitted as proposed Squareword operators. The
review requires direct and Gauss lowerings, exact width/overflow/rounding
semantics, packed and SIMD controls, and separate accounting for cross-lane
routing. The operator name alone is not evidence of a native multiplier.

Notation review assigns Y as the coefficient on the imaginary axis in
`X+Yi`. `MULTI` applies `i` to the whole value, while `MULTXI` and `MULTYI`
form basis terms. This prevents `MULTYI` from being misread as another complete
complex multiplication.

## Fixed point

The addendum introduces no unresolved critical or major finding. Implementation
remains held until a new Rust work package selects a bounded first experiment.
