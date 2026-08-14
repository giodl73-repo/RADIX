#!/usr/bin/env python3
"""Verify downloaded NetCDF objects against an S3 receipt manifest."""

from __future__ import annotations

import argparse
import csv
import hashlib
import json
from pathlib import Path
from typing import Iterable

import numpy as np
import xarray as xr


def digest(path: Path, algorithm: str) -> str:
    value = hashlib.new(algorithm)
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(8 * 1024 * 1024), b""):
            value.update(block)
    return value.hexdigest()


def find_file(name: str, roots: Iterable[Path]) -> Path:
    matches = [candidate for root in roots for candidate in root.rglob(name)]
    if not matches:
        raise ValueError(f"downloaded file not found: {name}")
    if len(matches) > 1:
        hashes = {digest(path, "sha256") for path in matches}
        if len(hashes) > 1:
            raise ValueError(f"conflicting downloaded copies: {name}")
    return matches[0]


def audit(row: dict[str, str], roots: list[Path], event_start: np.datetime64,
          event_end: np.datetime64) -> dict[str, str]:
    name = Path(row["object_key"]).name
    path = find_file(name, roots)
    expected_size = int(row["bytes"])
    if path.stat().st_size != expected_size:
        raise ValueError(f"{name}: size {path.stat().st_size} != {expected_size}")

    sha256 = digest(path, "sha256")
    integrity = "size_sha256_verified"
    if row["etag_semantics"] == "single_part_md5":
        local_md5 = digest(path, "md5")
        if local_md5 != row["s3_etag"]:
            raise ValueError(f"{name}: MD5 does not match single-part S3 ETag")
        integrity = "etag_md5_sha256_verified"

    with xr.open_dataset(path) as dataset:
        times = np.asarray(dataset["time"].values)
        start, end = times.min(), times.max()
        cadence = float(np.median(np.diff(times).astype("timedelta64[ms]").astype(float)) / 1000)
        overlaps = bool(end >= event_start and start < event_end)
        quality = {}
        for variable in sorted(name for name in dataset.variables if name.endswith("_qual")):
            values = np.asarray(dataset[variable].values)
            quality[variable] = float(np.mean(values > 0))
        velocity_flags_identical = ""
        if all(variable in dataset for variable in ("u_qual", "v_qual", "w_qual")):
            velocity_flags_identical = str(bool(
                np.array_equal(dataset["u_qual"].values, dataset["v_qual"].values)
                and np.array_equal(dataset["u_qual"].values, dataset["w_qual"].values)
            )).lower()
        dimensions = json.dumps(dict(dataset.sizes), sort_keys=True, separators=(",", ":"))

    audited = dict(row)
    audited.update({
        "event_overlap_status": "confirmed_overlap" if overlaps else "no_overlap",
        "local_sha256": sha256,
        "retrieval_status": integrity,
        "time_start_utc": np.datetime_as_string(start, unit="s"),
        "time_end_utc": np.datetime_as_string(end, unit="s"),
        "median_cadence_s": f"{cadence:g}",
        "dimensions": dimensions,
        "quality_flagged_fractions": json.dumps(quality, sort_keys=True, separators=(",", ":")),
        "velocity_flags_identical": velocity_flags_identical,
    })
    return audited


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--root", action="append", required=True, type=Path)
    parser.add_argument("--event-start", required=True)
    parser.add_argument("--event-end", required=True)
    args = parser.parse_args()

    with args.manifest.open(newline="", encoding="utf-8-sig") as handle:
        rows = list(csv.DictReader(handle))
    event_start = np.datetime64(args.event_start)
    event_end = np.datetime64(args.event_end)
    audited = [audit(row, args.root, event_start, event_end) for row in rows]
    fieldnames = list(rows[0]) + [
        "time_start_utc", "time_end_utc", "median_cadence_s", "dimensions",
        "quality_flagged_fractions", "velocity_flags_identical",
    ]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    with args.output.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=fieldnames)
        writer.writeheader()
        writer.writerows(audited)


if __name__ == "__main__":
    main()
