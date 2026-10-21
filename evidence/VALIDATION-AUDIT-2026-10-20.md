# Current validation completion audit

The goal is not complete. This reconciles the current IceLines/MISER validation
requirements with actual evidence, without running another performance experiment,
changing a threshold or redefining a failed gate as passed.

Authorities: IceLines design/plans/2026-10-03-browser-wasm-workbench.md section11.C,
design/specs/browser-sparse-season.md, the browser acceptance ledger, MISER-008/
010/011/012 and EXP024–026. Current consumer3844d42e and MISERb888b760 were clean
when inspected. Later compare/history/fantasy waves are not declared implemented.

|Requirement|Current evidence|Conclusion / remaining action|
|---|---|---|
|Native source/API/query/detail/export/refresh/rollback parity|EXP024:12 fresh native processes,95 lifecycle states,78 engine unit executions, source/normalizer guard|Scoped isolated native qualification passes; not production adoption|
|Actual browser-target WASM parity and memory/selection tradeoff|EXP025:36 fresh Node processes, exact web binding/WASM bytes, all95 native states/imports and independent windows|Passes this scope; Node is not Chromium or Android|
|Full original desktop workload|EXP026:4 corrected normal ABBA processes, all82 phases/75 packages/eight residents/905+332 imports/20 queries/restart|Execution and raw-counter checks pass; performance acceptance separate|
|Cold artifact browser functionality|Five exact-artifact Chromium suites: viewport/export/AX/detail, resident selection/eviction/unload, catalog and persisted refusals/retry, offline close/reopen|Passes local desktop scope; production source remains unchanged|
|Print output|24-page PDF, all933 ordered ranks/Unicode names/pace, bounds, two extractors|Passes exact generated artifact; no physical-printer/mobile claim|
|250MiB desktop private-byte comparison|Final private peaks387.793/386.047/399.109/386.371MiB; raw maxima independently verified|Fails all4; mixed pairs prevent repeatable whole-browser-saving claim|
|250MiB desktop summed-working-set comparison|Full666.648/667.398/688.645/672.359MiB; blank-prefix460.484–474.074MiB|Fails before app loading in all4 observed runs, as well as overall|
|500ms warm single-season filter comparison|20 committed samples/run; final warm-control maximum529.2438ms, cold maxima97.324/91.084ms|One control fails. Retain it; not evidence that cold caused the delay or that deployed-master timing regressed|
|Current private MISER hosted Linux checks|Latest recorded run39484014027, source306ae788, job118839623237 rejected before steps for payment/spending limits|Current main lacks hosted execution proof. Old failure does not establish current account balance or payment state; clearance question pending|
|Physical Android picker/touch/TalkBack/latency/resources|User explicitly deferred physical phone testing; narrow desktop emulation is not device evidence|Incomplete until device testing is available; do not claim a phone is disconnected merely because adb is unavailable|
|Production cold adoption and full repository/rich-density portability|Cold source remains isolated; prepared sparse scope omits roster/Tier2/internal caches by design|Not completed or implied by local parity. Preserve original scope and normalizer/API/rollback/resource conditions|

## Memory-counter clarification

The governing plan says “250 MiB desktop peak memory” but does not select an OS
counter. The existing runner compares BOTH process-private bytes and summed working
sets with250MiB. The owner previously declined raising the250MiB target; that decision
stands. Both checks and all failed results remain unchanged while the owner clarifies
whether both counters are intended acceptance gates, or private bytes govern and
summed working set stays separately reported. Neither proposal raises250MiB or
turns the existing386–399MiB private-byte failures into passes.

The raw-prefix audit reopens the compressed custody samples, verifies compressed
and expanded SHA256 and independently sums every process in each sample. It confirms
all blank samples precede the startup samples. Producer source waits for more than
three samples before setting startup and navigating to IceLines. The unchanged
normal-phase helper includes those blank samples in the whole-run maximum.

For these recorded samples, maximum(full run) >= maximum(blank prefix). Application
code has not loaded at that prefix; changing Rust structs cannot change already
recorded pre-navigation samples. This identifies an acceptance precondition needing
explicit metric/environment disposition, not an immutable lower bound for all future
machines, Chrome versions or operating-system states. Summed working sets can count
shared pages more than once; private bytes are not identical to physical resident RAM.
Do not subtract the baseline, filter PIDs, switch launch flags or drop a gate silently.

## External execution evidence

The GitHub API still lists39484014027 as the latest private MISER run. Its failure
annotation says the job did not start because account payments failed or the spending
limit needs increasing. The separate Ubuntu26 migration notice is not the failure.
The exact API responses are retained. The current account's billing state is not
proven by that historical annotation. Prior authorization to run Actions persists;
no fresh dispatch was made without a clearance signal, and no permission is requested
again. The owner was asked whether the billing issue is resolved.

The initial tooling inventory reports no installed WSL distributions, an absent
Docker Linux-engine pipe and adb not on PATH. These observations neither satisfy
private hosted Linux acceptance nor prove whether the phone is physically plugged
in. No distro, daemon, financial setting, device data or browser configuration was
modified.

One independent preparation step is now complete: official Android Platform-Tools
37.0.1-15733141 is extracted under target/android-platform-tools-20261020. The8,044,989B
versioned Google archive matches its official repository SHA1; SHA256 archive and
adb.exe identities are recorded in validation-android-tools-20261020.json.gz. Only
`adb version` ran successfully. PATH remains unchanged, no device command ran and
physical Android acceptance is still user-deferred. Tools and bundled license/notice
files stay in ignored target storage; binaries are not committed or published.
Source: [official Android Platform-Tools](https://developer.android.com/tools/releases/platform-tools).

When the user connects the phone and enables its USB-debugging authorization, the
task-local commands are ready:

```powershell
$icelinesAdb = 'C:\src\MISER\target\android-platform-tools-20261020\platform-tools\adb.exe'
& $icelinesAdb version
& $icelinesAdb devices -l
```

Then record actual device/Android/Chrome versions and the exact tested app/WASM
revision. Validate picker cancellation/import, real touch and TalkBack, responsive
views, saved/unsaved offline process reopening, full result/detail/export, resource
scope and end-to-end warm latency. Keep physical interaction, CDP diagnostics,
Android memory counters and desktop emulation distinct. Tool installation alone
does not satisfy any of these device gates.

## Disposition

Keep the full goal active and all incomplete requirements visible. Await the metric
clarification before changing counter policy, and account clearance before another
private hosted attempt. Physical Android remains user-deferred. Continue only work
that can resolve an actual open requirement; do not repeat the same normal workload
until its noise produces a preferred direction. Native/WASM gains remain preserved,
not substituted for browser/mobile/hosted acceptance. No merge/publication/adoption.

The raw audit/CI/environment custody is adjacent. This is an acceptance audit, not a
new measured optimization experiment. It does not change any task to done or assert
that the persistent goal's blocked threshold has been met.
