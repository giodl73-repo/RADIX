# ROOT-71 Plan: Negative Pell Publication Packaging

Status: draft-started

## Question

Can ROOT package the proof-complete negative Pell theorem into a reader-facing
Markdown packet without changing the theorem or pretending a rendered artifact
already exists?

## Deliverables

1. Reader-facing theorem packet.
2. Citation and attribution block.
3. Appendix map to ROOT proof packets.
4. Publication-readiness note separating Markdown package readiness from PDF
   or site publication.

## Validation Decision

`git diff --check` is required for this Markdown packaging pass.

PROOF validation is not required until ROOT creates a rendered public artifact
such as PDF, site page, or formal publication bundle.

## Roles

- Mathematical Custodian: verify theorem wording matches ROOT-65/70.
- Source Custodian: verify citation and attribution posture.
- Geometric Builder: confirm no diagram is required for this text-only packet.
- Biological Caution Editor: confirm no biological analogy appears.
- Symbolic Boundary Editor: confirm no symbolic reading appears.
- Portfolio Boundary Editor: keep this as ROOT-local publication packaging.
