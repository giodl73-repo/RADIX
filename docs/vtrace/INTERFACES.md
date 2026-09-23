# Interfaces

Owner: OXIGEN maintainer. No public language, crate, or wire API exists.

| ID | Boundary | Current contract | Compatibility / verification |
|---|---|---|---|
| OX-IF-001 | Contributor foundation command | PowerShell 7: `pwsh -NoProfile -File tools/check-foundation.ps1`; local repository files only; exit 0 on success, nonzero on missing files or broken supported local Markdown links | Human-readable output is not a stable machine API; test success and injected defects |
| OX-IF-002 | Experiment inputs and outputs | Planned task fixtures, independent oracle, provenance and complete trial record | OX-WP-001 freezes format and exact commands before trials; no format adopted now |
| OX-IF-003 | Rust boundary | Planned inspectable native Rust and explicit import assumptions | OX-WP-002/003 specify supported types, ownership, costs, errors and diagnostics before implementation |
| OX-IF-004 | External project integration | None | RUNE owns descriptors; runtime owners own teardown contracts; OX-REQ-006/007 remain deferred |

OX-IF-001 checks file targets of inline Markdown links and reference definitions;
external URLs and anchor existence are outside its scope. Repository paths are
resolved relative to the containing document and must remain in the checkout.
It neither fetches remote content nor runs third-party validators automatically.

Breaking a future experiment interface requires a spec revision, negative and
compatibility fixtures, and [change control](CHANGE_CONTROL.md). Foundation
conventions are contributor infrastructure, not product commands.
