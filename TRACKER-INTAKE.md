# TRACKER Intake Status

## Identity

| Field | Value |
|---|---|
| Repo | CONTOUR |
| Series | Knowledge Systems |
| Intended submodule path | `repos/knowledge-systems/contour/` |
| Repo type | research corpus / comparative-physics workbench |
| Primary role | Cross-scale study of structure formation, transitions, and observation effects in continuous systems |
| Source-corpus role | derived research corpus with preserved external/source custody |
| Default branch | `main` |
| First validation | `pwsh -File tools/validate-repo.ps1` |

## Chain placement

CONTOUR is not a shared runtime primitive. It publishes research artifacts and
may later use ROLES for review, MDLOOM for document validation, MDPATH for stable
cross-document addressing, and CROP/MDPORT/FLETCH for bounded evidence packets.
No sibling repository depends on it during foundation.

## Dependency posture

| System | Required now | Planned | Out of scope | Role |
|---|---:|---:|---:|---|
| ROLES | [x] | [ ] | [ ] | repo-local `.roles` and scientific fixed-point review |
| MDLOOM | [ ] | [x] | [ ] | Markdown and generated-report validation after migration |
| MDPATH | [ ] | [x] | [ ] | stable links when the corpus grows |
| CROP | [ ] | [x] | [ ] | bounded indexing/cropping of admitted evidence |
| MDPORT | [ ] | [x] | [ ] | portable evidence and reading packets |
| FLETCH | [ ] | [x] | [ ] | source registries and fetch/custody manifests |
| RLINE | [ ] | [x] | [ ] | only after repeated product-neutral numerical needs |
| METIS-CORE / RPLAN / RCOUNT | [ ] | [ ] | [x] | unrelated to foundation |

## Integration state

`local_governance_complete; tracker_integration_pending`.

The local repository exists at the intended TRACKER path, but it is not a
TRACKER submodule and has no remote. TRACKER registration, `.gitmodules`,
`repo-map.toml`, and submodule pointer updates must wait until Giovanni creates
or selects the remote and the child commit is reachable. The existing TRACKER
worktree also contains unrelated concurrent changes; this pulse does not edit or
commit over them.
