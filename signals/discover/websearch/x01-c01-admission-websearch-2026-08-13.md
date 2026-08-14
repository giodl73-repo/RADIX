---
skill: discover-websearch
topic: x01-c01-admission
date: 2026-08-13
claims_checked: 5
confirmed: 3
---

# X01 C01 admission — custody and operator audit

## Outcome seal

This audit retrieved all 16 C01 NetCDF files to verify identity and inspect
only headers, coordinate/time values, and the generic `CurrVel_QC` flag at the
frozen 100 m kernel. It never indexed, summarized, plotted, or derived
`CurrVelE_ADCP`, `CurrVelN_ADCP`, or `CurrVelUp_ADCP` values. The replay tool
enforces that boundary in
[`../../../methods/dimensional-regime-comparison/analysis/audit_c01_admission.py`](../../../methods/dimensional-regime-comparison/analysis/audit_c01_admission.py).

## Phase 1 — claims to ground

| # | Claim | Source | Why it matters |
|---:|---|---|---|
| 1 | The public C01 record resolves to a complete, hashable 16-file archive extending into 2025. | v1 custody gate | File identity and usable coverage precede any physical result. |
| 2 | The instrument is a 75 kHz Workhorse Long Ranger, resolving the public 600 kHz and inherited 150 kHz conflict. | v1 metadata conflict | Instrument frequency controls range and operator interpretation. |
| 3 | Every deployment has regular, admissible cadence and unambiguous east/north axes. | v1 operator gate | A mislabeled axis or irregular sampling can invalidate rotary inference. |
| 4 | At least eight deployments retain the frozen 100 m kernel and eight inertial periods of generic-good QC support. | v1 support gate | The target needs a viable pre-outcome pool before forcing selection. |
| 5 | C01 now passes full admission, including at least eight independently selected ERA5 event/control pairs. | v1 hypothesis | Stage A metadata alone cannot establish the forcing gate. |

## Phase 2 — evidence by claim

### Claim 1 — archive identity and coverage

- **Query 1:** `PANGAEA 995994 textfile netCDF files 2025`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994?format=textfile
  - Direct quote: “SiCO1_408_ADCP2510_20240321_20250808.nc.”
  - Relevance: The 16-row data matrix resolves the final file through
    2025-08-08; the landing-page end was the final deployment date.
- **Query 2:** `site:wiki.pangaea.de PANGAEA DOI link discovery item data`
  - Source: https://wiki.pangaea.de/wiki/Data_Access_and_Reuse
  - Direct quote: “The Landing Page as Access Hub.”
  - Relevance: PANGAEA documents DOI Signposting and typed `item` links as the
    supported machine-discovery route used here.
- **Verdict:** CONFIRMED. Sixteen files total 71,272,316 bytes; every local
  SHA-256 is recorded in the source manifest.

### Claim 2 — instrument identity

- **Query 1:** `site:vocab.nerc.ac.uk TOOL0056`
  - Source: https://vocab.nerc.ac.uk/collection/L22/current/TOOL0056/
  - Direct quote: “Teledyne RDI Workhorse Long Ranger 75 kHz ADCP.”
  - Relevance: Every velocity header points to this accepted device concept.
- **Query 2:** `Teledyne Workhorse Long Ranger ADCP frequency`
  - Source: https://www.teledynemarine.com/en-us/products/Pages/workhorse-long-ranger-adcp.aspx
  - Direct quote: “Frequency | 75 kHz.”
  - Relevance: The manufacturer's current product specification independently
    agrees with the header's persistent vocabulary identifier.
- **Verdict:** CONFIRMED at 75 kHz. The PANGAEA parameter-row 600 kHz label and
  inherited intake's 150 kHz entry are contradicted metadata, not alternative
  instruments supported by the files.

### Claim 3 — time and horizontal axes

- **Query 1:** `PANGAEA 995994 C01 NetCDF time coverage resolution`
  - Source: https://download.pangaea.de/dataset/995994/files/SiCO1_413_ADCP2510_20141110_20150323.nc
  - Direct quote from header: “time_coverage_resolution = PT2H.”
  - Relevance: The replay confirms all 16 files are regular at one or two
    hours, below the deployment-specific 2.46 h cadence limit.
- **Query 2:** `PANGAEA 995994 2021 CurrVelN_ADCP standard_name`
  - Source: https://download.pangaea.de/dataset/995994/files/SiCO1_403_ADCP22643_20210927_20221020.nc
  - Direct quote from header: “standard_name = eastward_sea_water_velocity.”
  - Relevance: The north-named variable's comment says northward, but its
    standard name says eastward. The strict frozen axis gate excludes it.
- **Verdict:** CONTRADICTED as stated. Cadence and time regularity pass in all
  files; unambiguous header axes pass in 15 of 16.

### Claim 4 — depth and QC support

- **Query 1:** `CF conventions depth positive down negative value`
  - Source: https://cfconventions.org/faq.html
  - Direct quote: “depth > 0 is below sea level.”
  - Relevance: Every file declares `DEPTH:positive = down` but stores negative
    below-sea-level cells, causing standard readers to mask the target cells.
- **Query 2:** `CF vertical coordinate negative depth positive up`
  - Source: https://cfconventions.org/Data/cf-conventions/cf-conventions-1.11/cf-conventions.pdf
  - Direct quote: “the positive attribute should be used to determine the sign convention.”
  - Relevance: The global positive-up convention and velocity-header
    `cell_depth` arrays allow the deterministic, outcome-free mapping
    `physical_depth = abs(cell_depth)`.
- **Verdict:** CONFIRMED for a Stage A candidate pool. Fourteen files have a
  75–125 m cell; two of those lack 8-period good-QC continuity, and one further
  file fails the axis gate, leaving 11 operator-candidate deployments.

### Claim 5 — full forcing admission

- **Query 1:** `ERA5 hourly time series global nearest grid point`
  - Source: https://www.ecmwf.int/en/forecasts/datasets/era5-hourly-time-series-data-single-levels-1940-present
  - Direct quote: “the nearest grid point is used instead.”
  - Relevance: The source can supply the frozen forcing selector but has not
    yet been retrieved for the 11 candidate deployment intervals.
- **Query 2:** `ERA5 single levels DOI CC-BY`
  - Source: https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels?tab=documentation
  - Direct quote: “DOI: 10.24381/cds.adbb2d47.”
  - Relevance: Forcing custody is identifiable; event/control manifests and
    eligible-pair count remain absent.
- **Verdict:** UNCONFIRMED. Stage A authorizes the forcing audit; it does not
  admit velocity outcomes.

## Phase 3 — atomic findings

| # | Finding | Verdict | Source |
|---:|---|---|---|
| 1 | The DOI exposes a supported text manifest and direct file items. | CONFIRMED | https://wiki.pangaea.de/wiki/Data_Access_and_Reuse |
| 2 | The data matrix contains 16 deployment files. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994?format=textfile |
| 3 | The final file covers data through 2025-08-08. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994?format=textfile |
| 4 | All 16 retrieved byte sizes and SHA-256 values are frozen locally. | CONFIRMED | https://download.pangaea.de/dataset/995994/files/ |
| 5 | Every velocity header cites NERC `TOOL0056`. | CONFIRMED | https://vocab.nerc.ac.uk/collection/L22/current/TOOL0056/ |
| 6 | `TOOL0056` and Teledyne identify a 75 kHz Long Ranger. | CONFIRMED | https://www.teledynemarine.com/en-us/products/Pages/workhorse-long-ranger-adcp.aspx |
| 7 | The PANGAEA 600 kHz catalogue label is wrong for these files. | CONTRADICTED metadata | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 8 | The inherited 150 kHz intake label is wrong for these files. | CONTRADICTED metadata | https://vocab.nerc.ac.uk/collection/L22/current/TOOL0056/ |
| 9 | All files have regular one- or two-hour coordinate cadence. | CONFIRMED | https://download.pangaea.de/dataset/995994/files/ |
| 10 | Fifteen files have unambiguous east/north standard names. | CONFIRMED | https://download.pangaea.de/dataset/995994/files/ |
| 11 | The 2021 file mislabels its north component as eastward. | CONTRADICTED operator row | https://download.pangaea.de/dataset/995994/files/SiCO1_403_ADCP22643_20210927_20221020.nc |
| 12 | All files have an internally inconsistent signed depth coordinate. | CONTRADICTED metadata | https://cfconventions.org/faq.html |
| 13 | The header `cell_depth` attribute supports a deterministic absolute-depth repair. | CONFIRMED | https://cfconventions.org/Data/cf-conventions/cf-conventions-1.11/cf-conventions.pdf |
| 14 | Two 2016 files have no cell within 75–125 m. | CONFIRMED exclusion | https://download.pangaea.de/dataset/995994/files/ |
| 15 | Two additional files lack eight periods of continuous QC 1/2 support. | CONFIRMED exclusion | https://download.pangaea.de/dataset/995994/files/ |
| 16 | Two cross-file overlaps exist; a next-file-start mask removes duplicate epochs. | CONFIRMED repair | https://doi.pangaea.de/10.1594/PANGAEA.995994?format=textfile |
| 17 | Eleven deployments survive all Stage A gates. | CONFIRMED | https://download.pangaea.de/dataset/995994/files/ |
| 18 | Full admission remains conditional on eight ERA5-selected matched pairs. | UNCONFIRMED | https://www.ecmwf.int/en/forecasts/datasets/era5-hourly-time-series-data-single-levels-1940-present |

Summary: 3 of 5 composite claims confirmed, 1 contradicted, and 1 unconfirmed.
Across 18 atomic findings, 13 are confirmed, 4 record contradicted metadata or
operator fields, and 1 remains unconfirmed.

## Phase 4 — unresolved claim

- **Claim:** C01 supplies at least eight complete event/time-shift/season-match
  pairs under the frozen ERA5 selector.
- **Searches attempted:** ERA5 product coverage, point-operator behavior, C01
  deployment coverage, and generic QC continuity.
- **Why unconfirmable:** The event and matched-control count is a computation
  from forcing coordinates, not a catalogue fact. No velocity is needed.
- **Alternative:** Retrieve only ERA5 10 m wind for the 11 Stage A deployment
  intervals, run the frozen selector, intersect with the frozen QC masks, and
  hash the manifests before velocity access.

## Phase 5 — amendments

1. **Corrected instrument custody:** use file-header `TOOL0056` and 75 kHz;
   retain 600/150 kHz as explicit contradicted metadata.
2. **Froze coordinate repairs:** physical depth is `abs(cell_depth)` under the
   declared positive-up header convention; each file stops before the next
   file's first timestamp to prevent duplicated epochs.
3. **Kept selection strict:** exclude the mislabeled 2021 axis file, two files
   without the target depth, and two files without eight-period good-QC runs.

## Decision

`PROCEED-STAGE-B`. C01 has 11 Stage A operator-candidate deployments. The
target is not fully admitted and all velocity outcomes remain sealed.
