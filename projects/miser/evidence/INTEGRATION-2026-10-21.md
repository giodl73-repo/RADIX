# IceLines optimization integration,2026-10-21

User-authorized merges completed: [PR111](https://github.com/giodl73-repo/ICELINES/pull/111)
borrowed reads, [PR112](https://github.com/giodl73-repo/ICELINES/pull/112) borrowed query,
and [PR113](https://github.com/giodl73-repo/ICELINES/pull/113) opt-in sparse prepared
ownership. Stack retargeting preserved exact original reviewed file trees and
archived old query/sparse heads on remote branches. The recorded merged commits
are3c78c9ab,df0f26d1,32f47126; raw receipt includes full hashes/tree equality.
Default storage remains unchanged; EXP024 cold-resident code remains isolated.

Post-merge audit identified newly published RUSTSEC-2026-0382/0381. Scoped
[PR115](https://github.com/giodl73-repo/ICELINES/pull/115) patches rustls-webpki
0.103.15→0.103.16 and webpki-roots1.0.7→1.0.10; no manifests/features or application
implementation changes. Merge393304d72518453a25371c4675356ceb3bee6dee has exactly
the reviewed3d52f03e tree3678f1fe26c70919e1ed2069bfe6d53953ba39af.
Audit reports zero vulnerabilities, two maintenance warnings remain visible;
1,351 native fetch/web tests pass, two doc snippets ignored. Active174-line
WASM normal-dependency graph excludes the patched TLS packages.

PR115 CI39536252758 and browser39536252764 passed before merge. Exact-master
[CI39538456527](https://github.com/giodl73-repo/ICELINES/actions/runs/39538456527)
and [Browser39538456649](https://github.com/giodl73-repo/ICELINES/actions/runs/39538456649)
both subsequently completed successfully. These are actual results, not queued
checks or inferred from another tree. Raw metadata and merge receipts are retained
under EXP027 custody. Broader dependency PR114 remains separate. No Pages publication.

This closes the historical111/112/113 merge and current consumer CI gaps, not
the250MiB/500ms/physical Android/private MISER hosted-Linux/adoption gates.
Existing EXP026 resource failures and user-deferred Android remain in force.
Public consumer CI success does not establish that private MISER billing is clear;
no private rerun was requested here. Old wave entries describe historical state;
this receipt supplies their current integration state.
