from __future__ import annotations

import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
import xarray as xr

ANALYSIS = Path(__file__).parents[1] / "upstream" / "analysis"
sys.path.insert(0, str(ANALYSIS))

from audit_event_manifest import audit  # noqa: E402


class AuditEventManifestTests(unittest.TestCase):
    def test_audits_overlap_cadence_quality_and_velocity_flags(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            path = root / "event.nc"
            times = np.array(
                ["2026-01-01T00:00:00", "2026-01-01T00:01:00", "2026-01-01T00:02:00"],
                dtype="datetime64[s]",
            )
            flags = np.array([0, 1, 1], dtype=np.int8)
            dataset = xr.Dataset(
                {
                    "u_qual": ("time", flags),
                    "v_qual": ("time", flags.copy()),
                    "w_qual": ("time", flags.copy()),
                },
                coords={"time": times},
            )
            dataset.to_netcdf(path, engine="scipy")
            content = path.read_bytes()
            row = {
                "object_key": "event.nc",
                "bytes": str(len(content)),
                "etag_semantics": "single_part_md5",
                "s3_etag": hashlib.md5(content).hexdigest(),  # noqa: S324
            }

            result = audit(
                row,
                [root],
                np.datetime64("2026-01-01T00:00:30"),
                np.datetime64("2026-01-01T00:01:30"),
            )

            self.assertEqual(result["event_overlap_status"], "confirmed_overlap")
            self.assertEqual(result["retrieval_status"], "etag_md5_sha256_verified")
            self.assertEqual(result["median_cadence_s"], "60")
            self.assertEqual(result["velocity_flags_identical"], "true")
            self.assertEqual(
                result["quality_flagged_fractions"],
                '{"u_qual":0.6666666666666666,"v_qual":0.6666666666666666,"w_qual":0.6666666666666666}',
            )


if __name__ == "__main__":
    unittest.main()
