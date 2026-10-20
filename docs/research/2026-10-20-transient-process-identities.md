# Transient process identity: measured roles and limits

Question: is the unexplained normal73.72MiB contribution a wrongly selected process
or a known browser utility? EXP021's two full diagnostics provide useful roles but
neither reproduces or identifies EXP020's old PID. Confidence high in the new
OS-reported utility identities, low in any retrospective identity/cause claim.

Both enriched runs retain chrome.mojom.UtilWin at about9.7MiB and no sampled ancestry
violations. Source background: Chromium's [UtilWin interface at immutable revision
1ae5dced](https://chromium.googlesource.com/chromium/src/+/1ae5dced2ce4ffb58e513232d63deb5eb6ce96c9/chrome/services/util_win/public/mojom/util_win.mojom)
defines a Windows helper with several operations, including file selection and
module inspection. This source is background, not matched/attested to the installed
153.0.8010.12 binary. Fetching that exact tag through the web tool failed; do not infer
which API this run invoked. A subtype is not a call stack or an app-causality proof.

Adopt: retain original counters and250MiB gate, classify only verified new identities.
Reject: retroactive UtilWin labeling, dropping unknown bytes, or treating enriched
runs as normal controls. Prototype next: dominant workbench renderer JS/backing-store
ownership inventory and evidence for the remaining target-unbound renderer. No
application optimization is selected from OS type information alone.

Local evidence: evidence/EXP-021.md, exp021-summary.json and exp021-custody.json.
