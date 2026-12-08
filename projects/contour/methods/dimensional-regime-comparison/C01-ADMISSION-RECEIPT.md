# C01 Stage A Admission Receipt

**Contract:** `X01-EARTH-CAL-v1`

**Verdict:** `PROCEED-STAGE-B`; 11 operator-candidate deployments; forcing gate
pending; velocity outcomes sealed

**Retrieval:** 2026-08-14 02:57–02:59 UTC over HTTPS; PANGAEA manifest UTF-8
SHA-256 `746235f7a2fc5efa6df2fdbca3425ddbd83fdbcb58246e78dcd03e900961d450`;
16 files; 71,272,316 bytes. File digests are hashes of this local retrieval,
not repository-published checksums.

## Evidence surface opened

| Surface | Accessed | Purpose |
|---|---:|---|
| PANGAEA landing page, Signposting headers, and 16-row text manifest | yes | DOI, rights, file identity, coordinates, deployment dates, URLs |
| complete NetCDF bytes | yes | local size and SHA-256 verification |
| global and variable headers | yes | conventions, time coverage, axes, instrument, orientation, accuracy, QC semantics |
| `TIME` coordinate values | yes | cadence, gaps, support, and cross-file overlap |
| signed cell-depth header attribute and `DEPTH` coordinate | yes | frozen 100 m kernel and sign-conflict audit |
| `CurrVel_QC` values at the frozen target cell | yes | generic flag-1/2 continuity only |
| horizontal or vertical velocity values | **no** | prohibited outcome |
| spectra, rotary products, figures, filtered velocity, papers reporting outcomes | **no** | prohibited outcome |

The source identities and hashes are in
[`../../provenance/x01-c01-source-manifest.csv`](../../provenance/x01-c01-source-manifest.csv).
The replayed per-file decisions are in
[`../../provenance/x01-c01-stage-a-audit.csv`](../../provenance/x01-c01-stage-a-audit.csv).
The public-evidence audit is
[`../../signals/discover/websearch/x01-c01-admission-websearch-2026-08-13.md`](../../signals/discover/websearch/x01-c01-admission-websearch-2026-08-13.md).

## Frozen repairs and exclusions

1. **Instrument:** the file-header NERC identifier `TOOL0056` fixes the model
   as a 75 kHz Workhorse Long Ranger. The catalogue's 600 kHz and inherited
   intake's 150 kHz labels are rejected.
2. **Depth:** files declare positive-down `DEPTH` while storing below-sea-level
   cells as negative values. Physical target depth is therefore
   `abs(CurrVelE_ADCP.cell_depth)` under the global positive-up convention.
   The threshold remains 100 +/- 25 m.
3. **QC:** only flags 1 (`good_data`) and 2 (`probably_good_data`) are admitted.
   Flags 0, 3, 4, 5, 7, 8, and 9 are not admissible support.
4. **Overlap:** a file's analysis epoch ends before the next file's first
   `TIME` coordinate. This removes a 4 h overlap in excluded 2016 material and
   a 789 h overlap at the 2024 deployment boundary.
5. **Axes:** the 2021 file is excluded because its north-named component has
   the eastward CF standard name. The prose comment is not used to override
   the strict axis gate.

## Stage A counts

| Disposition | Files | Meaning |
|---|---:|---|
| `operator_candidate` | 11 | regular cadence, known axes, target depth, and at least eight inertial periods of QC 1/2 support |
| `exclude_no_100m_kernel` | 2 | closest cells are about 280–290 m |
| `exclude_insufficient_qc_support` | 2 | longest good run is 134 h, below the roughly 157.7 h gate |
| `exclude_operator` | 1 | north component standard-name conflict |

All cadences are one or two hours, below the approximately 2.46 h limit. All
time-coordinate gaps within each masked file equal the nominal cadence. The
11 candidates have target cells from 93.44 to 106.44 m.

## Reproduction

After retrieving the 16 files listed in the source manifest into a local
directory:

```powershell
python methods/dimensional-regime-comparison/analysis/audit_c01_admission.py `
  provenance/x01-c01-source-manifest.csv audit-output.csv --root <download-directory>
```

The tool verifies bytes and SHA-256 before header access. It reads velocity
variable attributes but never their arrays. Its pinned NumPy/SciPy dependencies
are already in `requirements-test.txt`.

## Remaining admission gate

C01 is not yet fully admitted. Stage B must retrieve ERA5 hourly 10 m wind for
only the 11 candidate epochs, apply the already frozen event and two-control
selector, intersect windows with the frozen QC masks, and retain at least eight
complete matched pairs. The ERA5 retrieval, selector implementation, seed,
manifests, and hashes must freeze before any C01 velocity value is opened.
