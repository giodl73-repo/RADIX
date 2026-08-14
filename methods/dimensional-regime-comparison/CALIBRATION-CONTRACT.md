# X01 Earth Calibration Contract

**Contract version:** `X01-EARTH-CAL-v0`

**Status:** v0 closed `TECHNICAL`; sources not admitted; outcomes remained sealed

The public-metadata audit contradicted the premise that this pair was selected
without knowing the target consequence. The cyclone archive and publication
name the near-inertial response, supply `adcp_ni.nc`, and disclose the filter;
its moving ship also couples spatial and temporal structure outside limited
stationary intervals. The full receipt is
[`../../signals/discover/websearch/x01-earth-rotation-calibration-websearch-2026-08-13.md`](../../signals/discover/websearch/x01-earth-rotation-calibration-websearch-2026-08-13.md).

This v0 pair is retained as a failed design, not silently replaced. It does not
satisfy X01's Earth-calibration requirement. No velocity data were opened or
derived.

## Candidate pair

| Function | Case | Setting | Outcome-blind selection basis |
|---|---|---|---|
| anchor | `LAK-TAHOE-UPWELL-2018` | large lake | strong wind forcing, stratified rotating water, horizontal velocity array |
| target | `OCE-TC-NI-WAKE` | ocean | tropical-cyclone forcing, stratified rotating water, horizontal velocity profiles |

Both candidates were selected from
`upstream/inputs/p01-cases-intake-v0.csv`. Neither row is currently observation
eligible. Selection does not override its pending archive, metadata,
uncertainty, or mechanism audits.

## Frozen question

Can an outcome-blind physical and observation admission gate identify two
Earth systems whose velocity records transfer the local-Coriolis-normalized
frequency and hemisphere-correct rotary polarization of wind-driven
relaxation, while outperforming identical-process nulls?

The full hypothesis, thresholds, falsification tests, nulls, and outcome seal
are in
[`../../signals/discover/hypothesis/x01-earth-rotation-calibration-hypothesis-2026-08-13.md`](../../signals/discover/hypothesis/x01-earth-rotation-calibration-hypothesis-2026-08-13.md).

## Frozen admission gate

Before any outcome field is opened, each case must have:

1. traceable archive identity, version, rights, retrieval receipt, and hashes;
2. latitude, time basis, coordinate orientation, and local `f`;
3. horizontal velocity cadence no coarser than `P_f/8`;
4. at least `4 P_f` usable support per declared window;
5. no analysis gap longer than `P_f/4`;
6. declared vertical and temporal kernels, quality flags, and uncertainty;
7. event windows selected from forcing metadata without velocity outcomes;
8. retained and excluded physics plus boundary and stratification notes.

Failure is classified as `INCOMPATIBLE`, `UNRESOLVED`, or `TECHNICAL` before
outcomes are computed. No threshold may be relaxed after outcome inspection.

## Sealed diagnostic

| Field | Frozen rule |
|---|---|
| normalized peak | `r_f = |omega_peak| / |f|` |
| frequency pass | median `r_f` in `[0.85, 1.15]` for each case |
| polarization pass | hemisphere-correct rotary sign in at least 70% of eligible held-out windows in each case |
| principal null 1 | identical pipeline on event windows shifted by at least `2 P_f` |
| principal null 2 | forcing-mismatched windows selected without velocity outcomes |
| pair score | minimum system-level joint pass fraction |
| positive decision | both consequences pass in both systems and pair score beats both nulls |

The diagnostic implementation, estimator, resampling unit, and control-window
enumeration remain pending. They must be versioned and hashed before outcome
release; this document freezes their contracts, not an unreviewed algorithm.

## Prohibited substitutions

- paper-reported peak frequency for computed velocity outcome;
- feature lifetime for amplitude decay;
- temperature band or displacement for horizontal velocity;
- post-event window changes based on a spectrum or rotary plot;
- a different lake, storm, instrument, or processed product without closing
  this candidate as incompatible or unresolved first;
- a successful inertial result as evidence for zonal-jet or gas-giant transfer.

## Exit states

`POSITIVE`, `PARTIAL`, `NEGATIVE`, `INCOMPATIBLE`, `UNRESOLVED`, and
`TECHNICAL` are all complete reportable outcomes. Only `POSITIVE` or a
scientifically informative `NEGATIVE` with full custody can satisfy X01's
Earth-calibration requirement; neither automatically raises the public claim
above L2.

## Next authorized work

Author v1 from the new prior: use outcome-blind archive discovery, exclude
titles/descriptions/products that name or prefilter the held-out diagnostic,
and prefer a fixed ocean mooring over a moving ship. Keep this v0 contract and
its contradiction immutable except for provenance corrections.
