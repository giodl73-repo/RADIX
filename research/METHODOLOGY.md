# ROOT Research Methodology

ROOT borrows RMM's research discipline but adapts it for mathematics,
geometry, and symbolic interpretation.

## Philosophy

Every ROOT paper has three jobs:

1. prove or cite the mathematical claim precisely;
2. show the construction visually or geometrically;
3. label every wider meaning as source claim, analogy, interpretation, or open
   question.

No paper starts from wonder alone. Wonder is the entry point; proof and source
custody decide what can be published.

## Per-Paper Workflow

### Phase 1 - Plan

Create `research/<module>/publications/<paper-id>/plan.md` before drafting.

Each plan must include:

- problem,
- key claim,
- methodology,
- primary deliverable,
- source targets,
- null fallback,
- role-review gates,
- cross-paper interfaces.

### Phase 2 - Literature and Source Map

Before writing, produce or update a source note under `docs/research/` or the
paper folder.

For each external claim, record:

- title,
- author or institution,
- year when available,
- source class,
- claim supported,
- risk or contrary reading.

### Phase 3 - Draft

Draft only after the plan names the proof/construction path. Mathematical
claims need derivation. Historical, biological, aesthetic, and symbolic claims
need source class labels.

### Phase 4 - Role Review

Run the paper through `.roles/ROLE.md`.

Publication-facing work is not ready until every must-fix finding from these
roles is resolved:

- Mathematical Custodian,
- Geometric Builder,
- Source Custodian,
- Biological Caution Editor when natural form appears,
- Symbolic Boundary Editor,
- Portfolio Boundary Editor.

### Phase 5 - Publication Readiness

Before public release:

- run `git diff --check`;
- decide whether PROOF validation is required;
- confirm license and attribution text;
- confirm no private notes, unsupported biological claims, or social-media-only
  claims entered the publication.

## Claim Labels

Use these labels inline or in tables:

| Label | Meaning |
|---|---|
| theorem | exact mathematical proposition with proof or standard citation |
| construction | geometric or visual construction with stated assumptions |
| cited source claim | claim supported by a named external source |
| analogy | explanatory comparison, not identity or proof |
| interpretation | symbolic, philosophical, aesthetic, or historical reading |
| open question | unresolved question requiring research |

## Promotion Rule

ROOT can promote a claim into `corpus/canon/` only when it is a theorem,
standard definition, or source-grounded established result. Hypotheses and
interpretations stay out of canon.
