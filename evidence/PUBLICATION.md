# Foundation publication verification

Repository: https://github.com/giodl73-repo/MISER (private).
Foundation source/evidence pushed to main at `34962da80c3808e592b4c800208b04109fc55db6`;
remote ref matched the local commit and the working tree was clean.

Local Windows verification: 9 Rust tests pass; fmt and clippy with warnings denied pass;
repository/tracker check passes; all four retained reports validate; canonical ROLES
checker accepts the panel; safe library checks for wasm32-unknown-unknown. A check
build is not a browser demo or a deployed WASM validation.

Hosted Linux CI did not execute any steps. Run:
https://github.com/giodl73-repo/MISER/actions/runs/39085059365
Check annotation reports that recent account payments failed or the spending limit
needs increasing. This is an account billing blocker, not a compiler/test result.
No automatic reruns or billing changes were made. MISER-008 tracks clearing it and
then running CI on the current main. Linux-hosted acceptance remains unverified.

The publication receipt is committed with CI skipped to avoid another known blocked
run. Once account billing permits jobs, use the Actions rerun control (or push the
next validated change), and retain the successful current-source result.


## Current-source retry — 2026-10-20

Source306ae788c1e9c0dec5889c1bb83c002bd9e28ea5 adds a manual trigger to the same
single-job Linux workflow; no matrix or billing settings change. Local Windows
fmt, all-target strict Clippy, nine Rust tests and repository check pass again.
Push-triggered run39484014027 fails before any runner step executes. The fresh
annotation again says recent account payments failed or the spending limit needs
increasing. This is still an external account blocker, not a Linux test result.
Raw API run/jobs/annotation receipts: `hosted-ci-20261020/`. MISER-008 remains
blocked; no automatic retry loop is configured. After the account permits jobs,
run `gh workflow run check.yml --repo giodl73-repo/MISER --ref main` once and inspect
that current-source result. Public IceLines CI success does not prove private
MISER billing eligibility. No full Linux-hosted validation claim is made.
