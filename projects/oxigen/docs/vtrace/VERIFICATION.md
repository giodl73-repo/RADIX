# Verification

Commands below are the foundation procedure, not executed results.
Actual outcomes and tool revisions belong in [EVIDENCE](EVIDENCE.md).
Owner: Verification Engineer lens / OXIGEN maintainer.

| ID | Scope | Procedure | Expected result |
|---|---|---|---|
| OX-V-01 | OX-REQ-009, OX-IF-001 | `pwsh -NoProfile -File tools/check-foundation.ps1` | Required files and supported local link targets resolve |
| OX-V-02 | OX-REQ-009, OX-CR-01 | `pwsh -NoProfile -File tools/test-foundation.ps1` | Isolated missing-file, bad-link and path-boundary cases reject; valid fixtures pass |
| OX-V-03 | Role conventions | `python <roles-install>/tools/check_roles.py .`; `pwsh -NoProfile -File <roles-install>/tools/check-roles.ps1 -Path .` | No convention errors |
| OX-V-04 | Doctrine conventions | `python <pitfall-install>/tools/check_pitfall.py .`; optional PITFALL Rust CLI | Index/entry checks pass; OPEN items remain OPEN |
| OX-V-05 | Whitespace | `git diff --check` and staged equivalent before commit | No whitespace errors |
| OX-V-06 | Product requirements 001-008 | Package-specific independent, negative, differential and comparative tests | Pending; no product implementation or result exists |

Run foundation commands from the repository root. Official convention checkers
are separately installed tools, not TRACKER-relative dependencies. Their paths
and exact revisions are recorded when used. CI runs local L0 checks only;
external convention checks require an explicit installation.

Future requirements map through [TRACE](TRACE.md) to named packages. Missing
commands, toolchains, fixtures, numeric thresholds, and independent oracles must
be settled at each package entry, not silently waived at its exit.
