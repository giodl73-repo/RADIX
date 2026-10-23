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

## Evidence backlog recovered — 2026-10-22

Remote main verified equal to local46d1407134be84b39c151535780d4bdc97b0acae.
The original five commits after f1a339f are now published without rewriting their
trees/history: EXP029 result, EXP030 producer/result and EXP031 producer/result.
This closes the prior upload backlog; it does not revise their measurements.

The bounded buffered full push timed out. Recovery sent the five exact large
gzip blobs in2MiB prefix increments through an isolated index and temporary branch.
The final whole-main attempt still timed out: ordinary negative commit traversal
continued including blobs at their different paths. Temporary custom refs then
advertised those exact existing blob IDs, allowing the original main commits to
push sequentially. Final full-blob hashes matched their original Git object IDs.
No force push, changed evidence bytes, amended original commits or main merge.

All five incremental main pushes succeeded, then remote main matched local.
All five custom refs and the one temporary branch were deleted successfully.
An API-created annotated tag object used during diagnosis never received a tag ref.
Original failures, transfer scripts, successful pushes and cleanup receipts survive
under publication-recovery-20261022/ with compressed/expanded SHA256 custody.
Only the existing task-owned temporary refs were deleted; consumer worktrees stayed
untouched. The main pushes/transport commits use [skip ci]; no hosted retry or
billing change was requested. Private Linux acceptance and Android remain open.

The most recent experiment checks passed75 local Rust tests, strict Clippy,
formatting and repository references. Publication is not new browser, WASM,
whole-browser-memory or phone validation. In particular EXP031 rejects cached
scroll (12 complete-render Layout events in every ABBA process) and claims no
saved bytes. Original250MiB/500ms gates are unchanged.

## Billing cleared; actual Linux validation passed — 2026-10-23

After the owner added budget, the existing single-job run
[39966601245, attempt 2](https://github.com/giodl73-repo/MISER/actions/runs/39966601245/attempts/2)
completed successfully against then-current main producer
59ee86b42fc40839e9c76a91856407631e4bc58f. The job actually ran fmt, strict all-target
Clippy, all 89 Rust tests, repository/tracker checks, four retained-report
validations and the small release benchmark/validation. Job 120467759944 and
every required step report success. Original rejected attempt remains retained.
[Attempt-2 receipt hashes](exp038-hosted-attempt2-custody.json) cover the compressed
API JSON and complete job log in exp038-preflight-raw/. MISER-008 is now done.
This is Linux lab validation, not Linux execution of the separate ICELINES native
feature workloads. Subsequent evidence/documentation commits use local checks
and [skip ci]; no additional hosted matrix is needed.
