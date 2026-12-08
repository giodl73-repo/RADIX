---
skill: discover-websearch
topic: x01-earth-rotation-calibration
date: 2026-08-13
claims_checked: 5
confirmed: 2
---

# X01 Earth rotation calibration — public archive audit

## Audit boundary

This audit inspected public archive pages, rights statements, file manifests,
and methods text. It did not download, open, plot, or derive either candidate's
velocity data. Attempts by the web client to fetch a small Dryad README and
deployment log returned HTTP 403; attempts to resolve Zenodo NetCDF links
returned HTTP 429/size errors and yielded no file content. Those attempts are
recorded as custody facts, not outcome inspection.

The archive and paper pages expose outcome-bearing titles and prose. That known
contamination was recorded because the frozen contract already prohibited it
from setting thresholds or windows.

## Phase 1 — claims to ground

| # | Claim | Source of claim | Why it needs grounding |
|---:|---|---|---|
| 1 | The Tahoe archive has stable identity, reusable rights, version context, and identifiable source files. | Frozen hypothesis and intake row | Tahoe cannot enter the admission gate without custody. |
| 2 | Public Tahoe metadata can establish fixed observation geometry, cadence, forcing timing, and uncertainty without opening velocity outcomes. | Frozen admission gate | These fields determine whether Tahoe is physically and observationally eligible. |
| 3 | The tropical-cyclone archive has stable identity, reusable rights, version context, checksums, and a non-prefiltered horizontal-velocity product. | Frozen hypothesis and intake row | The target cannot be audited or reproduced otherwise. |
| 4 | The cyclone-wake observations can support the frozen time-frequency and rotary diagnostic without irreducible space-time aliasing. | Frozen admission gate | A moving ship can turn spatial structure into apparent temporal frequency. |
| 5 | The pair was selected from forcing and instrument metadata before the claimed near-inertial outcome was known. | Hypothesis Claim | If false, the experiment cannot test outcome-blind pair selection. |

## Phase 2 — web evidence

### Claim 1 — Tahoe custody

- **Query 1:** `site:datadryad.org 10.25338/B8033N license README deployment log`
  - Source: https://datadryad.org/dataset/doi%3A10.25338/B8033N
  - Direct quote: “Published Dec 03, 2020; Updated Dec 09, 2020 on Dryad.”
  - Relevance: Confirms DOI record chronology and repository custody.
- **Query 2:** `site:datadryad.org terms dataset license CC0 data Dryad`
  - Source: https://datadryad.org/publication_policy
  - Direct quote: “Dryad will make Accepted Datasets available to the public under a CC0 instrument.”
  - Relevance: Establishes Dryad's dataset distribution rule; the record shows no exception.
- **Query 3:** `Dryad B8033N ADCP archive files`
  - Source: https://datadryad.org/dataset/doi%3A10.25338/B8033N
  - Direct quote: “ADCP.7z” and “896.43 MB.”
  - Relevance: Identifies the velocity archive, but the public landing page does not display its file hash.
- **Verdict:** CONFIRMED, with hash retrieval still pending.

### Claim 2 — Tahoe operator and forcing metadata

- **Query 1:** `"The setup and relaxation of spring upwelling" ADCP sampling interval Lake Tahoe coordinates`
  - Source: https://tahoe.ucdavis.edu/sites/g/files/dgvnsk4286/files/inline-files/The%20setup%20and%20relaxation%20of%20spring%20upwelling%20in%20a%20deep%2C%20rotationally%20influenced%20lake.pdf
  - Direct quote: “velocity sampling period was 5 min.”
  - Relevance: The author-hosted paper reports cadence fine enough for the frozen gate at Lake Tahoe latitude.
- **Query 2:** `"The setup and relaxation" Lake Tahoe meteorological data 5 min ADCP`
  - Source: https://tahoe.ucdavis.edu/sites/g/files/dgvnsk4286/files/inline-files/The%20setup%20and%20relaxation%20of%20spring%20upwelling%20in%20a%20deep%2C%20rotationally%20influenced%20lake.pdf
  - Direct quote: “Meteorological data were collected at a 5-min time step.”
  - Relevance: A forcing-derived event selector appears feasible.
- **Query 3:** `site:datadryad.org B8033N deployment log mooring locations instrumentation`
  - Source: https://datadryad.org/dataset/doi%3A10.25338/B8033N
  - Direct quote: “log of mooring locations, deployment times, and instrumentation/instrument setup.”
  - Relevance: The needed geometry exists, but uncertainty fields, gaps, orientation, and usable window support require the README/log/archive audit.
- **Verdict:** UNCONFIRMED. Cadence and fixed moorings are supported; the complete frozen gate is not.

### Claim 3 — cyclone-wake custody

- **Query 1:** `site:zenodo.org/records/7601193 license version adcp_ni.nc ship_adcp.nc`
  - Source: https://zenodo.org/records/7601193
  - Direct quote: “Published February 2, 2023 | Version 0.1.”
  - Relevance: Confirms the immutable record version and publication date.
- **Query 2:** `site:zenodo.org/records/7601193 Creative Commons Attribution 4.0`
  - Source: https://zenodo.org/records/7601193
  - Direct quote: “Creative Commons Attribution 4.0 International.”
  - Relevance: Confirms record-specific reuse rights.
- **Query 3:** `"adcp_ni.nc" "ship_adcp.nc" Zenodo 7601193`
  - Source: https://zenodo.org/records/7601193
  - Direct quote: “ship_adcp.nc” and “md5:2df89c978858d960c05c7937c9be2751.”
  - Relevance: A non-prefilter-labeled ship product is separately identified from `adcp_ni.nc`, and every listed file has an MD5.
- **Verdict:** CONFIRMED.

### Claim 4 — cyclone-wake operator compatibility

- **Query 1:** `"Prolonged thermocline warming" shipboard ADCP sampling cadence coordinates`
  - Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC10293854/
  - Direct quote: “hull-mounted, 75-kHz acoustic Doppler current profiler.”
  - Relevance: Confirms horizontal velocity measurement, but not a fixed Eulerian kernel.
- **Query 2:** `"Prolonged thermocline warming" ship stationary 21 September October 12`
  - Source: https://eartharxiv.org/repository/object/5034/download/9958/
  - Direct quote: “the ship was only static from 21 Sep to Oct 3 and from Oct 9 to Oct 12.”
  - Relevance: Most of the record mixes ship translation and temporal evolution.
- **Query 3:** `site:pmc.ncbi.nlm.nih.gov PMC10293854 sampling moving ship apparent frequency`
  - Source: https://pmc.ncbi.nlm.nih.gov/articles/PMC10293854/
  - Direct quote: “would appear in measurements as an oscillation with frequency >2f.”
  - Relevance: The authors explicitly identify space-time aliasing capable of moving a feature outside the frozen frequency band.
- **Verdict:** UNCONFIRMED and high risk. Only the stationary intervals could remain eligible, subject to cadence, gaps, forcing-window, and independence checks.

### Claim 5 — outcome-blind selection

- **Query 1:** `site:zenodo.org/records/7601193 observational data near-inertial components`
  - Source: https://zenodo.org/records/7601193
  - Direct quote: “ocean velocities and their near-inertial components.”
  - Relevance: The archive description reveals the target consequence before selection.
- **Query 2:** `"Prolonged thermocline warming" bandpass 0.7f 1.3f`
  - Source: https://eartharxiv.org/repository/object/5034/download/9958/
  - Direct quote: “within the frequency range [0.7f, 1.3f].”
  - Relevance: The associated methods disclose a near-inertial filter overlapping the frozen `[0.85f, 1.15f]` target.
- **Query 3:** `site:zenodo.org/records/7601193 adcp_ni.nc`
  - Source: https://zenodo.org/records/7601193
  - Direct quote: “adcp_ni.nc.”
  - Relevance: Even the public file manifest names an outcome-derived product; no file content needs to be opened to know the candidate was outcome-labeled.
- **Verdict:** CONTRADICTED. The pair may calibrate code recovery, but cannot test outcome-blind pair selection as claimed.

## Phase 3 — findings table

| # | Claim | Evidence summary | Verdict | Source |
|---:|---|---|---|---|
| 1 | Tahoe identity | DOI landing page records publisher chronology. | CONFIRMED | https://datadryad.org/dataset/doi%3A10.25338/B8033N |
| 2 | Tahoe rights | Dryad distributes accepted datasets under CC0. | CONFIRMED | https://datadryad.org/publication_policy |
| 3 | Tahoe files | ADCP, pressure, temperature, README, deployment map, and log are enumerated. | CONFIRMED | https://datadryad.org/dataset/doi%3A10.25338/B8033N |
| 4 | Tahoe file identity | The landing page does not expose the ADCP archive checksum. | UNCONFIRMED | https://datadryad.org/dataset/doi%3A10.25338/B8033N |
| 5 | Tahoe cadence | Published methods report five-minute velocity sampling. | CONFIRMED | https://tahoe.ucdavis.edu/sites/g/files/dgvnsk4286/files/inline-files/The%20setup%20and%20relaxation%20of%20spring%20upwelling%20in%20a%20deep%2C%20rotationally%20influenced%20lake.pdf |
| 6 | Tahoe forcing | Published methods report five-minute meteorological sampling. | CONFIRMED | https://tahoe.ucdavis.edu/sites/g/files/dgvnsk4286/files/inline-files/The%20setup%20and%20relaxation%20of%20spring%20upwelling%20in%20a%20deep%2C%20rotationally%20influenced%20lake.pdf |
| 7 | Tahoe full gate | Orientation, quality, gaps, uncertainty, and window support still require file-level metadata. | UNCONFIRMED | https://datadryad.org/dataset/doi%3A10.25338/B8033N |
| 8 | Cyclone identity | Zenodo record 7601193 is versioned and DOI-addressed. | CONFIRMED | https://zenodo.org/records/7601193 |
| 9 | Cyclone rights | The record declares CC BY 4.0. | CONFIRMED | https://zenodo.org/records/7601193 |
| 10 | Cyclone hashes | The seven files have public MD5 values. | CONFIRMED | https://zenodo.org/records/7601193 |
| 11 | Cyclone raw candidate | `ship_adcp.nc` is distinct from the named near-inertial product, but its variable metadata remain unopened. | UNCONFIRMED | https://zenodo.org/records/7601193 |
| 12 | Cyclone instrument | Methods identify a hull-mounted 75-kHz ADCP. | CONFIRMED | https://pmc.ncbi.nlm.nih.gov/articles/PMC10293854/ |
| 13 | Cyclone operator | Ship movement makes much of the record a coupled spatial-temporal transect. | CONTRADICTED for a generic fixed-time-series interpretation | https://pmc.ncbi.nlm.nih.gov/articles/PMC10293854/ |
| 14 | Stationary salvage | Two stationary intervals exist, but their frozen-gate support is not yet established. | UNCONFIRMED | https://eartharxiv.org/repository/object/5034/download/9958/ |
| 15 | Outcome-blind selection | Archive title, description, filename, and methods expose the near-inertial result and filter. | CONTRADICTED | https://zenodo.org/records/7601193 |

Summary: 2 of 5 composite claims confirmed, 1 contradicted, and 2 unconfirmed.
Across the 15 atomic findings: 9 confirmed, 2 contradicted, and 4 unconfirmed.

## Phase 4 — ungrounded claims

- **Claim:** Tahoe satisfies the complete admission gate.
  - **Searches attempted:** paper sampling interval; Dryad deployment log;
    README_ADCP; archive landing-page metadata.
  - **Why unconfirmable:** Orientation, gaps, processing levels, uncertainty,
    and exact support live inside files the web client could not retrieve.
  - **Alternative:** Download only the small README, deployment log, and public
    manifest/checksum metadata in a later custody pulse; do not retrieve
    `ADCP.7z` until a replacement hypothesis is frozen.
- **Claim:** Stationary cyclone-wake intervals pass the frequency diagnostic's
  observation gate.
  - **Searches attempted:** primary methods; preprint methods; Zenodo manifest;
    stationarity dates.
  - **Why unconfirmable:** Cadence, coordinate variables, gaps, and stationary
    interval support require NetCDF header inspection. More importantly, the
    original selection claim is already contradicted.
  - **Alternative:** Do not inspect the NetCDF outcome source under v0. Select
    a new target using archive metadata that does not name or prefilter the
    held-out consequence.

## Phase 5 — amend

1. **Refine the selection query:** Search generic wind-event current-meter or
   ADCP archives whose titles and descriptions do not identify an inertial
   response; exclude sources that publish a prefiltered target variable.
2. **Increase operator diversity carefully:** Prefer a fixed ocean mooring for
   the replacement target so spatial translation cannot mimic temporal
   frequency; retain a moving-platform case later as a deliberate negative
   operator control.
3. **Escalate the contradiction:** Close hypothesis v0 without downloading
   velocity outcomes and author a replacement hypothesis with selection
   contamination as the new prior.

## Decision

`PIVOT`. Archive custody is promising, but v0 fails its own outcome-blind
selection premise. No empirical result has been computed, and this design
failure does not satisfy X01's Earth-calibration gate.
