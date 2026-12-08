#!/usr/bin/env python3
"""Compute instrument coverage and gaps from an audited event manifest."""

from __future__ import annotations

import argparse
import csv
from collections import defaultdict
from datetime import datetime, timedelta
import json
from pathlib import Path
from typing import Iterable, Mapping


def coverage(rows: Iterable[Mapping[str, str]], event_start: datetime,
             event_end: datetime) -> dict[str, object]:
    grouped = defaultdict(list)
    for row in rows:
        start = max(event_start, datetime.fromisoformat(row["time_start_utc"]))
        cadence = timedelta(seconds=float(row["median_cadence_s"]))
        end = min(event_end, datetime.fromisoformat(row["time_end_utc"]) + cadence)
        if end > start:
            grouped[row["instrument"]].append((start, end))

    total_seconds = (event_end - event_start).total_seconds()
    instruments = {}
    for instrument, intervals in sorted(grouped.items()):
        merged = []
        for start, end in sorted(intervals):
            if merged and start <= merged[-1][1]:
                merged[-1] = (merged[-1][0], max(merged[-1][1], end))
            else:
                merged.append((start, end))
        gaps = []
        cursor = event_start
        for start, end in merged:
            if start > cursor:
                gaps.append((cursor, start))
            cursor = max(cursor, end)
        if cursor < event_end:
            gaps.append((cursor, event_end))
        covered_seconds = sum((end - start).total_seconds() for start, end in merged)
        instruments[instrument] = {
            "coverage_fraction": covered_seconds / total_seconds,
            "covered_seconds": covered_seconds,
            "gap_seconds": total_seconds - covered_seconds,
            "gap_count": len(gaps),
            "gaps": [
                {
                    "start_utc": start.isoformat(),
                    "end_utc": end.isoformat(),
                    "duration_seconds": (end - start).total_seconds(),
                }
                for start, end in gaps
            ],
        }
    return {
        "event_start_utc": event_start.isoformat(),
        "event_end_utc": event_end.isoformat(),
        "event_duration_seconds": total_seconds,
        "instruments": instruments,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--event-start", required=True)
    parser.add_argument("--event-end", required=True)
    args = parser.parse_args()
    with args.manifest.open(newline="", encoding="utf-8-sig") as handle:
        rows = list(csv.DictReader(handle))
    result = coverage(
        rows,
        datetime.fromisoformat(args.event_start),
        datetime.fromisoformat(args.event_end),
    )
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
