#!/usr/bin/env python3
"""Audit C01 NetCDF custody, coordinates, time, and QC without reading velocity."""

from __future__ import annotations

import argparse
import csv
import hashlib
import math
from collections import Counter
from datetime import datetime, timedelta, timezone
from pathlib import Path

import numpy as np
from scipy.io import netcdf_file

EARTH_ROTATION_S_1 = 7.2921159e-5
TARGET_DEPTH_M = 100.0
TARGET_DEPTH_TOLERANCE_M = 25.0
CADENCE_DIVISOR = 8.0
GAP_DIVISOR = 4.0
SUPPORT_PERIODS = 8.0
GOOD_QC_MEANINGS = frozenset({"good_data", "probably_good_data"})
TIME_EPOCH = datetime(1950, 1, 1, tzinfo=timezone.utc)


def digest(path: Path) -> str:
    value = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(8 * 1024 * 1024), b""):
            value.update(block)
    return value.hexdigest()


def text(value: object) -> str:
    if isinstance(value, bytes):
        return value.decode("utf-8")
    return str(value)


def qc_mapping(variable: object) -> dict[int, str]:
    values = np.asarray(getattr(variable, "flag_values"), dtype=int)
    meanings = text(getattr(variable, "flag_meanings")).split()
    if len(values) != len(meanings):
        raise ValueError("CurrVel_QC flag_values and flag_meanings disagree")
    return dict(zip(values.tolist(), meanings, strict=True))


def longest_good_support_hours(times_days: np.ndarray, good: np.ndarray,
                               gap_limit_h: float) -> float:
    longest = 0.0
    start: int | None = None
    for index, accepted in enumerate(good):
        separated = index > 0 and (times_days[index] - times_days[index - 1]) * 24 > gap_limit_h
        if not accepted or separated:
            if start is not None:
                longest = max(longest, (times_days[index - 1] - times_days[start]) * 24)
            start = index if accepted else None
        elif start is None:
            start = index
    if start is not None:
        longest = max(longest, (times_days[-1] - times_days[start]) * 24)
    return float(longest)


def iso_from_days(value: float) -> str:
    instant = TIME_EPOCH + timedelta(days=float(value))
    return instant.isoformat(timespec="seconds").replace("+00:00", "Z")


def time_bounds(path: Path) -> tuple[float, float]:
    with netcdf_file(path, "r", mmap=False) as dataset:
        values = np.asarray(dataset.variables["TIME"].data, dtype=float)
    return float(values[0]), float(values[-1])


def audit_file(path: Path, row: dict[str, str],
               exclusive_end_day: float | None = None) -> dict[str, str]:
    if path.stat().st_size != int(row["bytes"]):
        raise ValueError(f"{path.name}: byte size differs from source manifest")
    local_hash = digest(path)
    if local_hash != row["sha256"]:
        raise ValueError(f"{path.name}: SHA-256 differs from source manifest")

    latitude = float(row["latitude_deg_n"])
    coriolis = 2 * EARTH_ROTATION_S_1 * math.sin(math.radians(latitude))
    period_h = 2 * math.pi / abs(coriolis) / 3600
    cadence_limit_h = period_h / CADENCE_DIVISOR
    gap_limit_h = period_h / GAP_DIVISOR
    support_limit_h = period_h * SUPPORT_PERIODS

    with netcdf_file(path, "r", mmap=False) as dataset:
        required = {"TIME", "DEPTH", "CurrVelE_ADCP", "CurrVelN_ADCP", "CurrVel_QC"}
        missing = required.difference(dataset.variables)
        if missing:
            raise ValueError(f"{path.name}: missing variables: {sorted(missing)}")

        time_variable = dataset.variables["TIME"]
        time_units = text(getattr(time_variable, "units"))
        if time_units != "days since 1950-01-01T00:00:00Z":
            raise ValueError(f"{path.name}: unsupported TIME units: {time_units}")
        times = np.asarray(time_variable.data, dtype=float).copy()
        if times.ndim != 1 or len(times) < 2:
            raise ValueError(f"{path.name}: TIME must contain at least two samples")
        source_end_day = float(times[-1])
        overlap_h = 0.0
        if exclusive_end_day is not None and exclusive_end_day < source_end_day:
            overlap_h = (source_end_day - exclusive_end_day) * 24
            times_mask = times < exclusive_end_day
            times = times[times_mask]
        else:
            times_mask = np.ones(len(times), dtype=bool)
        differences_h = np.diff(times) * 24
        if np.any(differences_h <= 0):
            raise ValueError(f"{path.name}: TIME is not strictly increasing")
        cadence_h = float(np.median(differences_h))
        max_gap_h = float(np.max(differences_h))
        regular = bool(np.all(np.abs(differences_h - cadence_h) <= 1 / 3600))

        east = dataset.variables["CurrVelE_ADCP"]
        north = dataset.variables["CurrVelN_ADCP"]
        qc = dataset.variables["CurrVel_QC"]
        if east.dimensions != ("DEPTH", "TIME") or north.dimensions != ("DEPTH", "TIME"):
            raise ValueError(f"{path.name}: horizontal velocity dimensions changed")
        if qc.dimensions != ("DEPTH", "TIME"):
            raise ValueError(f"{path.name}: CurrVel_QC dimensions changed")
        east_name = text(getattr(east, "standard_name"))
        north_name = text(getattr(north, "standard_name"))
        axes_ok = (
            east_name == "eastward_sea_water_velocity"
            and north_name == "northward_sea_water_velocity"
        )

        # Outcome seal: only the velocity variable's header attribute is used.
        # Neither east.data nor north.data is accessed anywhere in this audit.
        cell_height_m = np.asarray(getattr(east, "cell_depth"), dtype=float)
        north_cell_height_m = np.asarray(getattr(north, "cell_depth"), dtype=float)
        if not np.array_equal(cell_height_m, north_cell_height_m):
            raise ValueError(f"{path.name}: east/north cell-depth headers disagree")
        depth_m = np.abs(cell_height_m)
        target_index = int(np.argmin(np.abs(depth_m - TARGET_DEPTH_M)))
        target_depth_m = float(depth_m[target_index])
        target_below_sea_level = bool(cell_height_m[target_index] < 0)
        depth_ok = (
            abs(target_depth_m - TARGET_DEPTH_M) <= TARGET_DEPTH_TOLERANCE_M
            and target_below_sea_level
        )

        depth_coordinate = dataset.variables["DEPTH"]
        raw_depth = np.asarray(depth_coordinate.data, dtype=float).copy()
        depth_positive = text(getattr(depth_coordinate, "positive"))
        depth_coord_conflict = bool(depth_positive.lower() == "down" and np.any(raw_depth < 0))

        mapping = qc_mapping(qc)
        accepted_codes = {code for code, meaning in mapping.items() if meaning in GOOD_QC_MEANINGS}
        if not accepted_codes:
            raise ValueError(f"{path.name}: QC metadata define no accepted codes")
        qc_values = (
            np.asarray(qc.data[target_index, :], dtype=int).copy()[times_mask]
            if depth_ok else np.array([], dtype=int)
        )
        good = np.isin(qc_values, sorted(accepted_codes))
        support_h = longest_good_support_hours(times, good, gap_limit_h) if depth_ok else 0.0

        cadence_ok = cadence_h <= cadence_limit_h
        gap_ok = max_gap_h <= gap_limit_h
        support_ok = support_h >= support_limit_h
        if not depth_ok:
            status = "exclude_no_100m_kernel"
        elif not (cadence_ok and gap_ok and regular and axes_ok):
            status = "exclude_operator"
        elif not support_ok:
            status = "exclude_insufficient_qc_support"
        else:
            status = "operator_candidate"

        counts = Counter(qc_values.tolist())
        qc_counts = ";".join(f"{code}:{counts[code]}" for code in sorted(counts))
        sensor_reference = text(getattr(east, "sensor_reference"))

        return {
            **row,
            "local_sha256_verified": "true",
            "source_time_start_utc": iso_from_days(float(times[0])),
            "source_time_end_utc": iso_from_days(source_end_day),
            "analysis_time_end_utc": iso_from_days(float(times[-1])),
            "cross_file_overlap_h": f"{overlap_h:.3f}",
            "coriolis_s_1": f"{coriolis:.9g}",
            "inertial_period_h": f"{period_h:.6f}",
            "median_cadence_h": f"{cadence_h:.6f}",
            "max_time_gap_h": f"{max_gap_h:.6f}",
            "time_regular_1s": str(regular).lower(),
            "axes_ok": str(axes_ok).lower(),
            "sensor_reference": sensor_reference,
            "target_depth_m": f"{target_depth_m:.2f}",
            "target_depth_index": str(target_index),
            "depth_gate_ok": str(depth_ok).lower(),
            "depth_coordinate_conflict": str(depth_coord_conflict).lower(),
            "accepted_qc_codes": ";".join(map(str, sorted(accepted_codes))),
            "target_qc_counts": qc_counts,
            "longest_good_support_h": f"{support_h:.3f}",
            "required_support_h": f"{support_limit_h:.3f}",
            "stage_a_status": status,
        }


def audit_manifest(manifest: Path, root: Path) -> list[dict[str, str]]:
    with manifest.open(newline="", encoding="utf-8-sig") as handle:
        rows = list(csv.DictReader(handle))
    if not rows:
        raise ValueError("source manifest is empty")
    bounds = [time_bounds(root / row["file"]) for row in rows]
    if any(bounds[index][0] >= bounds[index + 1][0] for index in range(len(bounds) - 1)):
        raise ValueError("source manifest files are not ordered by first TIME coordinate")
    audited = []
    for index, row in enumerate(rows):
        next_start = bounds[index + 1][0] if index + 1 < len(bounds) else None
        audited.append(audit_file(root / row["file"], row, next_start))
    return audited


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--root", required=True, type=Path)
    args = parser.parse_args()

    rows = audit_manifest(args.manifest, args.root)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
