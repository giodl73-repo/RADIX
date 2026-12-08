# Pulse 01 · Workspace foundation and intake

The [project catalog](../../../../projects/README.md) records the source pins and their standalone project paths. The [role panel](../../../../.roles/ROLE.md) and [scoped license](../../../../LICENSE.md) govern subsequent changes.

## Validation

- \`cargo test --locked --manifest-path projects/miser/Cargo.toml --workspace\`
- \`git diff --check\`
- Verify all changed relative Markdown targets and catalog entries.
- Exercise the affected project's documented original validation when changing its workbench or outputs.

SQUAREBIT and MISER passed their workspace suites. CONTOUR passed its repository validator. ROOT and OXIGEN passed their documentation checks.
