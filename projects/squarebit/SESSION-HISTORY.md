# Squarebit Session History

This file reconstructs the project history from repository artifacts and the
Copilot session that produced most of the current uncommitted research tree.

## Repository state

- Repository: `C:\src\squarebit`
- Branch: `main`
- Recorded HEAD: `c29b2f8` (`Establish Squarebit Rust foundation`,
  2026-08-09)
- Current research work is largely uncommitted. Do not reset or discard the
  working tree when resuming.
- Canonical current context: `CONTEXT.md`
- Research execution order: `docs/ALGORITHM-ROADMAP.md`
- Active wave:
  `context/waves/2026-08-13-guarded-flip-atomicity-spec/`

## 2026-08-09 through 2026-08-13

Source Copilot session:
`18c8f96d-cb6b-46b2-9c69-b94344f49717`

### Foundation and evidence rules

- Defined Squarebit as the product state `(x, y) in B^2`, not a scalar
  four-level value.
- Established strict separation between mathematical equivalence,
  implementation, synthetic simulation, architectural hypotheses, and
  physical-device claims.
- Required matched packed-bit, bitplane, SIMD, lookup, radix, and CAS controls
  before admitting a Squarebit-specific advantage.

### LLM investigation

- Implemented four-state quantization, grouped arithmetic, trained-weight
  projection, exact additive fitting, whole-model quality evaluation, and an
  x86-64 AVX2 kernel bakeoff.
- The exact additive fitter reproduced all 6,144 frozen oracle cases and
  improved fitting speed by 46.1132x.
- Whole-model evaluation covered 302,956 paired positions. All two-bit
  variants had severe absolute quality loss.
- Additive `g32` was dominated by uniform INT4 `g64` at equal total storage.
  Additive `g64` retained only a conditional tradeoff.
- The K7 kernel pair did not produce reproducible packed-axis admission:
  eight of 96 nondominance directions changed between processes. Eleven
  warm-cache `ADD-LUT` `g64` lanes survived both runs, but no packed-bitplane
  additive lane did.

### Device and circuit investigation

- Specified the hypothesized Squaresistor as a two-gate, two-output device:
  `(GX, GY) -> (IX, IY)`.
- Rejected dual-gate scalar-output devices, colocated conventional
  transistors, and four-level conductance cells as substitutes for the
  required independently sensed product state.
- Implemented a bounded synthetic compact model and native-operator circuit
  reference in Rust.
- Preserved the boundary that these results are synthetic simulation, not
  SPICE, TCAD, layout signoff, fabrication, calibrated silicon, or measured
  CPU evidence.

### Bright-spot sweep

- Compared guarded atomics, graph/state layouts, representation switching,
  LLM arithmetic, and related candidate workloads against strong conventional
  controls.
- The strongest candidate was workload-conditioned row/plane state layout.
- The measured row/plane runtime pair was ultimately null: selected layouts
  remained nondominated on owner fixtures, but dynamic switching achieved zero
  strict phase-shift wins after conversion costs.
- The resulting architectural conclusion was narrow: exposed dimensions are
  useful for modeling and falsifiable experiments, but no superior computing
  architecture has yet been demonstrated.

### Compositional language encoding

- Froze and implemented WP-SQ-073/074 over:
  - a 64-meaning navigation corpus;
  - a 128-meaning, two-template event corpus;
  - IID, lexical, cross-feature, and template-transfer splits;
  - product-state, packed-feature, factored, whole-symbol, and learned dense
    controls.
- Two identity-matched accepted release reports reproduced benchmark identity
  `747342d6f7426cfb715ad04adb3e6b0f5712471f79917467f9925082efcc345d`.
- Factored representations generalized across the systematic synthetic
  holdouts. Whole-symbol controls failed on unseen combinations.
- Product-state and ordinary packed features tied exactly by alias design.
- Final disposition: **accepted, semantic-only**. Explicit factorization is
  useful for these synthetic language tasks, but the benefit is not
  Squarebit-specific and does not establish a broad NLP or hardware claim.

## Current resume point

The latest completed wave is WP-SQ-074. Its retained reports are under:

`target/research/compositional-language-encoding/`

The accepted result is documented in:

- `docs/COMPOSITIONAL-LANGUAGE-ENCODING-RESULT.md`
- `context/waves/2026-08-13-compositional-language-encoding-reference/README.md`
- `context/waves/2026-08-13-compositional-language-encoding-reference/ROLE-REVIEW.md`

WP-SQ-075 now admits the next bounded specification:

- `specs/GUARDED-FLIP-ATOMICITY.md`
- `context/waves/2026-08-13-guarded-flip-atomicity-spec/`

WP-SQ-076 is reserved for the Rust reference. It must compare packed CAS and
the `AtomicSquarebit` wrapper as exact aliases, retain deterministic
guard-changing histories and bounded linearizability checks, and keep any
one-step primitive hypothetical.
