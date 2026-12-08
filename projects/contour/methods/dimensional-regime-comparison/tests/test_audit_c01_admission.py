from __future__ import annotations

import csv
import hashlib
import sys
import tempfile
import unittest
from pathlib import Path

import numpy as np
from scipy.io import netcdf_file

ANALYSIS = Path(__file__).parents[1] / "analysis"
sys.path.insert(0, str(ANALYSIS))

from audit_c01_admission import audit_file  # noqa: E402


class AuditC01AdmissionTests(unittest.TestCase):
    def make_file(self, path: Path) -> None:
        with netcdf_file(path, "w") as dataset:
            dataset.createDimension("TIME", 100)
            dataset.createDimension("DEPTH", 3)
            dataset.time_coverage_start = "2026-01-01T00:00:00Z"
            dataset.time_coverage_end = "2026-01-09T06:00:00Z"
            time = dataset.createVariable("TIME", "f8", ("TIME",))
            time[:] = np.arange(100) / 12
            time.units = "days since 1950-01-01T00:00:00Z"
            depth = dataset.createVariable("DEPTH", "f8", ("DEPTH",))
            depth[:] = [-120, -100, -80]
            depth.positive = "down"
            east = dataset.createVariable("CurrVelE_ADCP", "f8", ("DEPTH", "TIME"))
            east.standard_name = "eastward_sea_water_velocity"
            east.cell_depth = np.array([-120, -100, -80], dtype=float)
            east.sensor_reference = "http://vocab.nerc.ac.uk/collection/L22/current/TOOL0056/"
            north = dataset.createVariable("CurrVelN_ADCP", "f8", ("DEPTH", "TIME"))
            north.standard_name = "northward_sea_water_velocity"
            north.cell_depth = np.array([-120, -100, -80], dtype=float)
            qc = dataset.createVariable("CurrVel_QC", "b", ("DEPTH", "TIME"))
            qc.flag_values = np.array([1, 2, 4, 9], dtype=np.int8)
            qc.flag_meanings = "good_data probably_good_data bad_data missing_value"
            qc[:] = 1
            east[:] = 999  # Sentinel outcome values; the audit must never inspect them.
            north[:] = -999

    def row(self, path: Path) -> dict[str, str]:
        content = path.read_bytes()
        return {
            "event": "synthetic",
            "deployment_date": "2026-01-01",
            "latitude_deg_n": "37.3795",
            "longitude_deg_e": "11.5920",
            "file": path.name,
            "url": "https://example.invalid/synthetic.nc",
            "bytes": str(len(content)),
            "sha256": hashlib.sha256(content).hexdigest(),
        }

    def test_audits_only_coordinates_time_attributes_and_qc(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "synthetic.nc"
            self.make_file(path)
            result = audit_file(path, self.row(path))

            self.assertEqual(result["stage_a_status"], "operator_candidate")
            self.assertEqual(result["target_depth_m"], "100.00")
            self.assertEqual(result["accepted_qc_codes"], "1;2")
            self.assertEqual(result["axes_ok"], "true")
            self.assertEqual(result["depth_coordinate_conflict"], "true")

    def test_rejects_hash_mismatch_before_header_access(self) -> None:
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "synthetic.nc"
            self.make_file(path)
            row = self.row(path)
            row["sha256"] = "0" * 64
            with self.assertRaisesRegex(ValueError, "SHA-256"):
                audit_file(path, row)


if __name__ == "__main__":
    unittest.main()
