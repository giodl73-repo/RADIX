# Provenance

This directory records where migrated work came from, what changed, and which
artifacts must preserve byte identity.

## Upstream

- repository: `https://github.com/giodl73-repo/RESONANCE.git`
- local source during foundation: `C:\src\rmm`
- source branch: `agent/it3-macroscopic-atom-audit`
- extraction design commit: `7c2eaa90`
- naming commit: `4b1fd4a6`
- concept module commit: `22d294d6`
- worked-comparison commit: `d4009c02`
- frozen Planetary Fluid Atlas commit:
  `864b7e6e77dde2ddb66a4a09e090bfd6c6d0b762`
- fluid-regime source commit:
  `9f99dc99a1d00cb7eee1b07090154f822b6146ce`
- IT³ intake/discover commit:
  `0650fe0a2a83260b8cc8bc42d973592550ff5e0f`

Short commit IDs above are navigation aids only. Pulse 02 must resolve them to
full object IDs in its file-level manifest before migration.

## Rules

- source-authored and generated files are identified separately;
- frozen evidence receives source and destination SHA-256 receipts;
- links, licenses, citations, schemas, and tests are dependencies;
- migration does not raise an artifact's evidence level;
- synthesized Class B material cites its source but is not copied wholesale.
