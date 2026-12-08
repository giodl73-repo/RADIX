import unittest
from datetime import datetime

from event_coverage import coverage


class EventCoverageTests(unittest.TestCase):
    def test_merges_intervals_and_counts_gaps(self):
        rows = [
            {"instrument": "x", "time_start_utc": "2021-01-01T00:00:00", "time_end_utc": "2021-01-01T00:00:09", "median_cadence_s": "1"},
            {"instrument": "x", "time_start_utc": "2021-01-01T00:00:05", "time_end_utc": "2021-01-01T00:00:14", "median_cadence_s": "1"},
        ]
        result = coverage(rows, datetime.fromisoformat("2021-01-01T00:00:00"), datetime.fromisoformat("2021-01-01T00:00:20"))
        instrument = result["instruments"]["x"]
        self.assertEqual(instrument["covered_seconds"], 15)
        self.assertEqual(instrument["gap_seconds"], 5)
        self.assertEqual(instrument["gap_count"], 1)

    def test_clips_to_event_window(self):
        rows = [
            {"instrument": "x", "time_start_utc": "2020-12-31T23:59:00", "time_end_utc": "2021-01-01T00:00:20", "median_cadence_s": "10"},
        ]
        result = coverage(rows, datetime.fromisoformat("2021-01-01T00:00:00"), datetime.fromisoformat("2021-01-01T00:00:20"))
        self.assertEqual(result["instruments"]["x"]["coverage_fraction"], 1.0)


if __name__ == "__main__":
    unittest.main()
