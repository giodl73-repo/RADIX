# Change Control

Owner: OXIGEN maintainer. Controlled items: requirements, specs, interfaces,
semantics, task corpus, acceptance thresholds, review decisions, and public claims.

Before implementation, name affected IDs and the owner-approved wave scope.
Review through the applicable .roles lenses; update trace and work-package
dispositions. Define thresholds before running comparative trials. Preserve prior
failed results and record reasons for any revised experiment.

One VTRACE deliverable at a time; record fixed-point findings or named deferrals.
New syntax, runtime, or native effects require a design review, not only a doc
checker pass. Implementation commits and downstream adoption remain separate.

Use an isolated feature branch/worktree for experiments after foundation.
Commit scoped changes only after relevant L0/L1/L2 checks. Push the child before
TRACKER records its gitlink; never update unrelated child pointers.
