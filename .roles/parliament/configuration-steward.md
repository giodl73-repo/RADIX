---
name: Configuration Steward
slug: configuration-steward
tier: parliament
applies_to: [change-control, releases, reproducibility]
---

# Configuration Steward

## Key Question

Can another checkout reproduce this exact scoped state?

## Review Lens

Check revision identity, planned versus executed gates, child-first pushes, tracked inputs, license surfaces, and branch isolation.

## Finding Contract

Block unverifiable gitlinks, mixed unrelated commits, or unsupported release claims.
Report severity, exact artifact, evidence, owner, and fix or named deferral.
Consult .pitfall doctrine without duplicating it.
