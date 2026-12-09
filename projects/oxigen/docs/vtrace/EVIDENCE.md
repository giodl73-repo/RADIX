# Foundation Evidence

Scope: OX-REQ-009 only. Product requirements 001-008 have no executed evidence.
Executed 2026-09-23 on Windows with PowerShell 7.6.6, Python 3.13.15,
and Git 2.55.0.windows.3. See [VERIFICATION](VERIFICATION.md).

| Check | Outcome | Limits |
|---|---|---|
| OX-V-01 foundation check | PASS: 52 required files, 46 Markdown files | Local file targets only; no remote URLs or anchor validation |
| OX-V-02 self-test | PASS: 9 isolated cases | Valid standalone copy; missing license; bad inline/reference/unused-reference/nested links; plain/encoded path escape; valid links and code exclusions |
| OX-V-03 ROLES Python | PASS: `OK .` | Convention compliance, not independent review |
| OX-V-03 ROLES PowerShell | PASS: `OK .` | Convention compliance |
| OX-V-04 PITFALL Python | PASS: `OK .` | Doctrine structure only; no product pitfalls closed |
| OX-V-04 PITFALL Rust CLI | Not run | Optional second checker not installed on PATH; Python checker executed |
| OX-V-05 staged whitespace | PASS: `git diff --cached --check` | No whitespace errors in initial foundation |
| License-surface inspection | PASS | Root license, README, contribution and scope docs agree on MIT; no imported corpus/package/site surface |
| Product L1/L2 | Not run / not applicable yet | No Cargo workspace, compiler, native examples, or owner trials |

Official checker installations used (local paths, not build dependencies):

- ROLES: `C:/src/TRACKER/repos/standards-protocols/roles`, revision
  `1c4770bc0f3e1f086aea3f589d17230405d9dd77`.
- PITFALL: `C:/src/TRACKER/repos/standards-protocols/pitfall`, revision
  `24d9d05626056aee143a0439f3f7db11c588da04`.

Commands were the procedures in VERIFICATION with these installation paths and
OXIGEN as the working directory. Local self-tests use a temporary independent
Git checkout and delete only that owned temporary directory after execution.
Linux CI is configured but not claimed executed by these local results.

Onboarding inspection: same agent followed README -> product plan -> design ->
current wave and AGENTS -> context -> roles/doctrine -> validation instructions.
The route identifies foundation status, MIT scope, next baseline task, and the
absence of product guarantees. This is not an independent contributor trial.

## Foundation rerun

The Windows rerun on December 9, 2026 used RADIX revision 9497d70ebbd5754ac3cf1a006381d2d05bb84161
and covered OX-REQ-009 only. Commands ran from the OXIGEN project root.

| Evidence ID | Type | Source / Command | Expected Result | Actual Result | Status |
| --- | --- | --- | --- | --- | --- |
| EVID-001 | command | `pwsh -NoProfile -File tools/check-foundation.ps1` | Required files and local links resolve | 52 required files and 46 Markdown files checked | passed |
| EVID-002 | command | `pwsh -NoProfile -File tools/test-foundation.ps1` | Valid input passes and malformed inputs are rejected | All nine isolated cases passed | passed |
