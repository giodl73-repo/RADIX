# EXP011: complete-browser sparse backend comparison

Question: does EXP010's actual sparse prepared owner reduce whole-Chromium process
memory under the unchanged consumer acceptance workload? Native allocation and
Node WASM capacity improvements do not answer this question. Four fresh browser
runs in default/sparse/sparse/default order test directional repeatability, not a
statistical universal speed or memory claim. Retain any regression and target fail.

Both artifacts use one clean IceLines commit (PR113 plus explicit build flag and
feature metadata); only the selected WASM backend and corresponding build identity
differ. Use the real browser-release WASM profile, pinned wasm-bindgen and identical
locked frontend. A retained sparse raw module may be reused only after exact hash
and unchanged Rust/manifest/lock verification; compile the default mode from the
same worktree. Bind for web and run the normal frontend/offline-shell builder.
Record hashes of every artifact and verify them before replay. Fixture staging
uses the pinned75 catalog rather than generating a different corpus from local LFS.

Keep the existing Windows memory runner and sampler unchanged: Chromium launch,
1280x800 viewport, all 75 packages in order, eight resident windows, both 20242025
regular/playoff archive imports, 20 warm queries and engine restart. Corpus catalog
SHA256 is8d18e4e646d40197bde3048a0d1b3c8dffa7258aeb6d921ebd237088f542dab6;
archive SHA256 is23ab90d4306c18299ac68d35389bc75edea5ce454765c40b6c66c6248b34d8ca.
All required phases and full result counts must complete. Preserve raw reports and
compressed process traces, source/feature/build/archive/browser provenance, sampler
cadence and limitations. Complete compilation before OS measurements.

Report peak sampled private bytes and summed working sets independently. The fixed
250MiB criterion stays fixed, with no blank-browser subtraction for acceptance.
Shared working-set pages and sampler gaps prevent exact physical-memory claims.
The processes exclude the Node runner/server/sampler, as documented by the existing
sampler; these exclusions are unchanged. No Android, publication or merge claim.
If attribution is useful, separate diagnostic runs may force main/worker GC only
after the normal phases. Their interventions do not count as a budget improvement.
