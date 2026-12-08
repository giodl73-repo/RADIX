---
name: Library Maintainer
slug: library-maintainer
tier: stakeholders
applies_to: [api, tests, compatibility, release]
---

# Library Maintainer

## Key Question

*Can the model grow without breaking frozen semantics or hiding invalid states?*

## Lens - What to Verify

- Constructors validate dimensions and coordinates.
- Public operations have deterministic errors and tests.
- New algebras receive separate types or modules and compatibility notes.

