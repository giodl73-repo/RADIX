# WP-SQ-053 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/LLM-TENSOR-FIT.md`,
`docs/LLM-TENSOR-SOURCE.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The weighted projection enforces exactly one parallelogram constraint while preserving its limited claim. |
| Information Theory Auditor | pass | Both fitted families retain four indices/two bits; reconstruction error is not capacity. |
| Computer Architecture Realist | defer | This wave measures codebook fitness only and supplies no decode, movement, or kernel cost. |
| Device Physics Reviewer | defer | No physical cell property is implicated by weight reconstruction. |
| Experimental Methodologist | pass | Source, tensors, layers, groups, sampling, fit, thresholds, and negative controls are frozen before outcomes. |
| Prior-Art & Novelty Auditor | pass | Scalar quantization and weighted constrained projection are conventional mathematics with no novelty claim. |
| Reliability Steward | pass | Digest, dtype, shape, finite-value, parse, cluster, and arithmetic failures are explicit. |
| Algorithm Researcher | pass | Reconstruction penalty directly tests whether the additive codebook restriction is tolerable on trained weights. |
| ISA & Compiler Designer | defer | Tensor fitness does not establish an executable target lowering. |
| Notation & Semantics Editor | pass | Unrestricted optimum, fixed projection, nearest reassignment, residual, SSE, and energy-normalized penalty are distinct. |
| Citation & Evidence Editor | pass | Model identity, license, hosted object, revision, and digest have nearby source custody. |
| Benchmark Numeracy Checker | pass | Raw-sum aggregation, group denominators, percentile rules, and threshold fractions are specified. |
| Research Integrity & Provenance | pass | The sample is architecture-stratified and value-independent; raw weights remain external and digest-pinned. |
| Fault & Security Boundary | pass | Safetensors is parsed through a maintained Rust library, inputs are bounded, and raw weights remain outside version control. |
| Library Maintainer | pass | Fitting logic can be tested independently from the file adapter and report command. |
| Research Panel | pass | The experiment can support or falsify additive codebook fitness without claiming perplexity or hardware benefit. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LTF-001 | critical | Tensor selection after seeing results would permit cherry-picking. | Closed: layers, projection types, group sizes, and stratified ordinals are frozen before download. |
| LTF-002 | major | A random tiny model would not test trained weight structure. | Closed: the source is the trained SmolLM2-135M base model. |
| LTF-003 | major | Lloyd iteration could be initialization-dependent and miss the scalar baseline optimum. | Closed: ordered 1-D four-means uses exhaustive boundary enumeration with deterministic ties. |
| LTF-004 | major | Projection could be mislabeled the best Squarebit quantizer. | Closed: it is explicitly a weighted projection of the unrestricted means; global constrained fitting is deferred. |
| LTF-005 | major | Per-group percentage averaging could distort aggregate error. | Closed: aggregate penalties use summed SSE and energy. |
| LTF-006 | major | Mutable model identity could break reproducibility. | Closed: full repository revision and model-file SHA-256 are required in source and output. |
| LTF-007 | major | Raw model weights could accidentally enter the public repository. | Closed: downloads are confined to ignored `target/research/`; only aggregate reports may be retained. |
| LTF-008 | minor | Sampling the first groups could overrepresent early rows. | Closed: 256 evenly stratified complete row-group ordinals span each tensor. |

## Fixed point

WP-SQ-053 is admitted. There are no unresolved critical or major findings.
WP-SQ-054 may add Rust safetensors ingestion, the deterministic fitter,
projection, aggregation, and aggregate report. Perplexity, downstream quality,
global constrained optimality, runtime, hardware, security beyond ingestion,
reduced-error, and novelty claims remain held.
