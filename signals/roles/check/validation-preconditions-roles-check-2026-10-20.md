---
skill: roles-check
topic: validation-preconditions
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# Validation completion/precondition review

Six single-agent lenses reviewing the completion audit, raw retained prefix sums,
source ordering, plan wording and current API/tooling observations. No independent
reviewers, new benchmark, changed metric or closed acceptance item is claimed.

|Lens|Finding|Severity|Remedy / disposition|
|---|---|---|---|
|layout|Native heap cannot substitute for browser totals|P3|Keep EXP024/025/026 metrics distinct|
|layout|Summed working sets include shared-page multiplicity|P2 resolved|Label the metric, never call it exact RAM|
|layout|No application allocation exists before first navigation|P3|Check source ordering and retained pre-startup samples; no universal future-floor claim|
|measure|A prefix maximum mathematically contributes to the full maximum|P2 resolved|Reopen compressed raw samples, verify both hashes and independently sum all PIDs|
|measure|Plan names peak memory without an OS counter|P2 resolved|Ask for intended counter; both current gates remain until answered|
|measure|One control529ms is not a cold regression proof|P3|Retain actual failure with exact scope and no causal assertion|
|safety|Dropping a check would silently redefine acceptance|P2 resolved|No code/flag/counter/threshold changes in this audit|
|safety|Old billing annotation is not current financial state|P2 resolved|Retain latest executed failure; clearance remains unknown pending owner answer|
|safety|Missing adb does not prove phone disconnected|P3|Record tooling only; user-deferred physical evidence stays incomplete|
|consumer|Five browser suites cover local cold composite only|P3|Do not promote to current deployed source or mobile acceptance|
|consumer|Private Linux is distinct from public hosted consumer CI|P3|Keep exact old source/job and missing current-main execution explicit|
|consumer|Later whole-repository/rich-density scope is still open|P3|No full replacement or rollout from prepared-owner tests|
|teach|All recorded blank working-set gates fail before app loading|P3|Explain observed prefix and source ordering, not an immutable browser floor|
|teach|Private250MiB still fails under either proposed counter choice|P3|No implication that clarification alone fixes the application|
|teach|Audit evidence is not an optimization experiment|P3|No new performance percentage, adoption or benchmark label|
|keeper|A latest failure cannot justify unlimited repeated dispatches|P3|No fresh attempt without clearance signal; earlier authorization persists|
|keeper|Goal completion/blocked status needs its own audit|P2 resolved|Goal stays active; this document does not assert the three-turn blocked threshold|
|keeper|Raw observations must remain reviewable|P3|Seven exact gzip audit/CI/environment/tooling/check sources plus original EXP026 custody references|

Roles6; P1:0; P2:6 resolved within document scope; P3:12. Approved only as an honest
completion audit with pending decisions clearly stated. Top finding: reconcile
counter meaning before further app-only optimization is presented as a path to a
gate already failing in the pre-navigation prefix. Measure/consumer/safety agree
that clarification is not a waiver and that private-byte failures remain real.
Three amendments:1 explicit raw full>=prefix accounting/source order;2 no assumption
about current billing or physical connection from historical failures/tool absence;
3 original gates/statuses intact with exact requirement/evidence map and pending
owner questions. No task is marked complete and no publication/merge is approved.

Independent readiness: official task-local Android tools checksum-verified and
adb version37.0.1-15733141 checked. No device commands or PATH changes. Initial
no-adb-on-PATH inventory is historical and remains true for PATH; explicit local
executable now available. No physical-device acceptance implied.68 tests, strict
Clippy/fmt/repository checker pass for this documentation/evidence-only change.
