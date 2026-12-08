---
skill: discover-websearch
topic: x01-earth-calibration-v1-candidate
date: 2026-08-13
claims_checked: 5
confirmed: 4
---

# X01 Earth calibration v1 — held-out target discovery

## Search boundary

This search used only public landing pages, catalogue metadata, rights,
instrument descriptions, coordinates, date coverage, and file-manifest
structure. No C01 NetCDF file, velocity value, velocity-derived quality field,
spectrum, figure, or associated result paper was opened. The search therefore
selects an archive, not a successful outcome.

Lake Tahoe is no longer represented as outcome blind. Its title and paper make
the rotational response known, so v1 uses it only as a disclosed development
anchor. The prospective claim concerns transfer to one held-out target.

## Claims checked

| # | Claim | Why it matters |
|---:|---|---|
| 1 | PANGAEA C01 is a fixed, generically described ocean current archive whose public metadata do not name the held-out inertial diagnostic. | Target selection must not depend on the desired outcome. |
| 2 | C01 has enough public custody and instrument metadata to freeze a target before outcome access. | A DOI alone is not an observation contract. |
| 3 | Public C01 metadata establish cadence, gaps, coordinates, orientation, and vertical support well enough to pass the frozen gate. | These fields decide whether the diagnostic is observable. |
| 4 | ERA5 can define wind-event and control windows independently of C01 velocity over the archive period. | Window selection must not look at the outcome. |
| 5 | C01 is a lower-contamination v1 target than the two other fixed-mooring finalists. | Candidate choice needs an explicit search-process receipt. |

## Evidence by claim

### Claim 1 — generic fixed target

- **Query 1:** `site:doi.pangaea.de/10.1594/PANGAEA.995994 "Hydrodynamics from mooring C01"`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Direct quote: “Hydrodynamics from mooring C01 at 409 m depth.”
  - Relevance: The title names the instrument setting, not an inertial result.
- **Query 2:** `site:doi.pangaea.de/10.1594/PANGAEA.995994 ADCP 409 m Sicily current`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Evidence: The landing page describes a moored ADCP and generic current,
    direction, echo-intensity, and temperature observations.
- **Verdict:** CONFIRMED. Public metadata reveal that velocity exists but do
  not label a near-inertial product, peak, polarization, or event response.

### Claim 2 — custody and instrument identity

- **Query 1:** `PANGAEA 995994 license publication DOI registration curation`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Evidence: The record identifies authors, publication date 2026-07-14, DOI
    registration date 2026-08-12, CC BY 4.0, and enhanced curation.
- **Query 2:** `PANGAEA 995994 Workhorse Long Ranger velocity accuracy calibrated`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Direct quote: “velocity accuracy of 5 mm/s.”
  - Relevance: The record supplies instrument class, stated resolution, and a
    calibration assertion; file-level calibration identity remains pending.
- **Verdict:** CONFIRMED for target freeze, not yet for data admission.
  The public parameter row calls the mounted device 600 kHz, while the archive
  abstract says Workhorse Long-Ranger and the inherited intake row says
  150 kHz. Exact model/frequency therefore remains an admission conflict.

### Claim 3 — complete observation gate

- **Query 1:** `site:doi.pangaea.de/10.1594/PANGAEA.995994 SICO1_409 ADCP netCDF`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Evidence: The catalogue exposes 32 deployment/file rows and coverage from
    2013-10-18 through 2024-03-21 at median 37.379556 N, 11.586169 E.
- **Query 2:** `PANGAEA 995994 sampling interval cadence orientation bins gaps`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Evidence: The public landing page does not state sampling cadence, time
    gaps, velocity-axis convention, cell geometry, or a usable 100 m bin.
- **Verdict:** UNCONFIRMED. These are mandatory header/QC checks after freeze;
  no velocity outcome may be opened to rescue a failing operator.
  The abstract also says 2013–2025 while catalogue coverage ends 2024-03-21;
  file rows, not either aggregate label, must determine usable coverage.

### Claim 4 — independent forcing selector

- **Query 1:** `site:ecmwf.int ERA5 hourly estimates global wind 1940 present`
  - Source: https://www.ecmwf.int/en/forecasts/dataset/ecmwf-reanalysis-v5
  - Direct quote: “ERA5 provides hourly estimates.”
  - Relevance: The forcing record spans every C01 deployment.
- **Query 2:** `site:cds.climate.copernicus.eu reanalysis-era5-single-levels DOI CC-BY hourly`
  - Source: https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels?tab=documentation
  - Evidence: The catalogue supplies DOI 10.24381/cds.adbb2d47 and a CC-BY
    licence for the hourly single-level product.
- **Query 3:** `ERA5 hourly time series nearest grid point resolution 10m wind`
  - Source: https://www.ecmwf.int/en/forecasts/datasets/era5-hourly-time-series-data-single-levels-1940-present
  - Evidence: The point product uses the nearest grid point; the parent ERA5
    record is about 31 km resolution and combines model and observations.
- **Verdict:** CONFIRMED with a declared operator limitation: ERA5 is a coarse
  reanalysis forcing proxy, not a local anemometer or surface-stress truth.

### Claim 5 — fixed-mooring bakeoff

- **Query 1:** `PANGAEA Y3-1 Yermak Plateau ADCP sampling instruments lost dislocated`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.974314
  - Evidence: Y3-1 supplies one-hour raw ADCP sampling and calibration/schedule
    material, but its record notes loss and displacement of instruments after
    mooring damage.
- **Query 2:** `PANGAEA M6 Filchner current velocity ADCP one hour processing report`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.964715
  - Direct quote: “sampling interval ... 1h.”
  - Relevance: M6 has a long fixed record and processing report, but its high
    latitude, ice, continental-slope setting adds a larger regime and operator
    burden for this first transfer.
- **Query 3:** `PANGAEA 995994 C01 latitude date coverage mooring ADCP`
  - Source: https://doi.pangaea.de/10.1594/PANGAEA.995994
  - Evidence: C01 is temperate, fixed, in the same hemisphere and a similar
    latitude band to the Tahoe anchor, and has no disclosed damage note.
- **Verdict:** CONFIRMED as a pre-outcome selection decision. It is not a claim
  that C01 will pass cadence, geometry, quality, or the held-out diagnostic.

## Atomic findings

| # | Finding | Verdict | Source |
|---:|---|---|---|
| 1 | C01 has a stable DOI-addressed PANGAEA identity. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 2 | Its title and abstract are generic with respect to the frozen inertial consequence. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 3 | The platform is a fixed mooring rather than a translating ship survey. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 4 | The record declares CC BY 4.0 and enhanced curation. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 5 | It names an ADCP, nominal depth, accuracy, resolution, and regular calibration. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 6 | It enumerates 32 segmented deployment/file rows over more than ten years. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 7 | Latitude and longitude are public at deployment and aggregate levels. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 8 | File-level immutable hashes are not exposed on the inspected landing page. | UNCONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 9 | Cadence, gaps, axes, bins, and velocity-quality semantics require sealed header/QC inspection. | UNCONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |
| 10 | ERA5 covers the full C01 period with hourly global estimates. | CONFIRMED | https://www.ecmwf.int/en/forecasts/dataset/ecmwf-reanalysis-v5 |
| 11 | The ERA5 single-level archive has a DOI and CC-BY licence. | CONFIRMED | https://cds.climate.copernicus.eu/datasets/reanalysis-era5-single-levels?tab=documentation |
| 12 | ERA5 point forcing is a reanalysis/grid operator, not a site measurement. | CONFIRMED | https://www.ecmwf.int/en/forecasts/datasets/era5-hourly-time-series-data-single-levels-1940-present |
| 13 | Y3-1 has adequate nominal cadence but a disclosed mooring-damage complication. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.974314 |
| 14 | M6 has adequate nominal cadence but a more distant polar-ice/slope regime. | CONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.964715 |
| 15 | C01 is the least-burdened held-out target among these finalists before file inspection. | CONFIRMED | Candidate bakeoff above |
| 16 | The C01 instrument frequency conflicts between the PANGAEA device row and inherited intake. | UNCONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 and [`../../../methods/dimensional-regime-comparison/upstream/inputs/p01-cases-intake-v0.csv`](../../../methods/dimensional-regime-comparison/upstream/inputs/p01-cases-intake-v0.csv) |
| 17 | Public abstract and catalogue fields disagree on whether coverage extends into 2025. | UNCONFIRMED | https://doi.pangaea.de/10.1594/PANGAEA.995994 |

Summary: 4 of 5 composite claims confirmed and 1 unconfirmed. Across 17 atomic
findings, 13 are confirmed and 4 remain unconfirmed.

## Ungrounded fields and stopping rule

The public record does not establish cadence, time regularity, gaps, velocity
orientation, valid-bin geometry, quality flags, processing provenance, exact
instrument frequency, coverage through 2025, or file-level hashes. Those are
not minor omissions. C01 becomes `INCOMPATIBLE`
if its sealed metadata fail a frozen physical/operator threshold, and
`UNRESOLVED` if the threshold cannot be evaluated without reading an outcome.

The next authorized access is limited to catalogue/file identity, NetCDF
headers, coordinate variables, non-velocity instrument attributes, and quality
masks. Velocity arrays and every velocity-derived figure or statistic remain
sealed until admission, diagnostic implementation, and hashes are fixed.

## Decision

`PROCEED` to hypothesis and contract freeze with C01 as the sole held-out
target. Do not yet claim that it is eligible, positive, or research-ready.
