# OXIGEN

**Checked semantics for native Rust.**

OXIGEN investigates whether validated values, consuming state transitions, and
scoped task lifetimes can be easier to author and maintain without weakening
Rust's guarantees or hiding runtime costs.

**Status: foundation and evaluation planning.** No compiler, language grammar,
runtime package, or measured productivity improvement is available yet.

## Start here

- [Product plan](PRODUCT_PLAN.md): candidates, alternatives, and adoption gates.
- [Mission](docs/vtrace/MISSION.md): users and success criteria.
- [Evaluation design](docs/vtrace/DESIGN.md): direct Rust, enhanced Rust, and a
  minimal syntax candidate compared on the same owner tasks.
- [Current wave](context/waves/2026-09-23-foundation/WAVE.md): next work.
- [Review](docs/vtrace/REVIEW.md): scope and evidence limits.

The first contributor command validates this documentation foundation:

```powershell
pwsh -NoProfile -File tools/check-foundation.ps1
```

This is a repository check, not a product CLI.

## Portfolio boundary

RUNE owns neutral contract descriptors. Codeprints contributes compatibility
and generation-evaluation precedents. CRAFT provides compiler-design precedents.
FERRIS owns build and validation orchestration. OXIGEN currently has no runtime
dependency on these projects and no adopted downstream consumers.

A Rust library or derive may be the best outcome. A separate source language
must earn its complexity against that baseline.

## License

Original software and ordinary technical documentation are [MIT licensed](LICENSE).
Third-party materials keep their own terms. See [licensing scope](docs/LICENSING.md)
and [contribution rules](CONTRIBUTING.md).
