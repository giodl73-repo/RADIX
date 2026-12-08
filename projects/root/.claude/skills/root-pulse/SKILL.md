---
name: root-pulse
description: Execute one bounded ROOT pulse and update repo-local wave evidence.
allowed-tools:
  - Read
  - Write
  - Glob
  - Grep
  - Bash
---

# ROOT Pulse

Use for one complete ROOT slice.

Read `AGENTS.md`, `CONTEXT.md`, `context/waves/PHASES.md`, the active
`WAVE.md`, the target pulse, and `.roles/ROLE.md` before editing.

Pulse checklist:

1. State the evidence class for each new claim.
2. Update source notes when adding biological, historical, or natural-form
   claims.
3. Run role review for publication-facing claims.
4. Update pulse status and validation.
5. Run `git diff --check`.
