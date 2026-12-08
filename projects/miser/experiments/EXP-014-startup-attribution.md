# EXP014: cold startup process attribution

Question: which renderer/worker/process lifetimes accompany the pre-package startup
cost that already exceeds250MiB? Hypothesis: a distinct service-worker renderer is
the dominant incremental startup process. Support requires direct trace URL/target/
thread-to-PID evidence, the same role pattern in two fresh runs, and a corresponding
change when the service worker actually stops. Refute a distinct-process claim if
trace maps it into the page renderer; leave unproven if mapping/lifetime is absent.
Process totals alone cannot assign allocations to one thread or prove causality.

Use unchanged retained restored sparse artifact023138e8, Chromium153 default
Playwright launch and1280x800 viewport, service workers allowed, and the existing
Windows process sampler. Record trace metadata/events, CDP process types/targets,
service-worker version updates and main heap/DOM at blank, catalog-ready,
offline-ready,15s/40s idle, one loaded season/detail, and engine restart.
Require at least eight OS samples per stage; preserve raw traces, sampler gaps,
failures, source and artifact identities. Never attach a new worker debugger,
force GC, hide UI, block service workers, modify library auto-attach, change launch
flags or claim memory acceptance. Existing Playwright attachment is observed.

This is a startup diagnostic, not the complete75-package normal benchmark. Tracing
and CDP observation may alter costs/lifetimes. EXP013 normal controls remain the
resource-gate evidence. No product change, publication or budget waiver. Android
and private hosted Linux billing stay separate. Review all six lenses after results.

Primary protocol reference: ChromeDevTools/devtools-protocol browser_protocol.json,
Tracing/Target/SystemInfo/ServiceWorker domains. Inspect actual pinned Playwright
protocol types and observed trace fields rather than assuming worker/PID mappings.
https://github.com/ChromeDevTools/devtools-protocol/blob/master/json/browser_protocol.json
