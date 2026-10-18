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
