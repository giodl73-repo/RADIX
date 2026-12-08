import math
import unittest

from regime_calculator import EARTH_OMEGA_S_1, calculate


class RegimeCalculatorTests(unittest.TestCase):
    def test_complete_row(self):
        row = {
            "case_id": "synthetic",
            "central_body": "earth",
            "latitude_deg": "30",
            "U_m_s": "2",
            "U_unc_m_s": "0.1",
            "L_m": "10000",
            "H_m": "100",
            "g_m_s2": "9.81",
            "g_prime_m_s2": "0.02",
            "N_s_1": "0.01",
            "shear_s_1": "0.005",
            "nu_m2_s": "0.000001",
            "wave_speed_m_s": "1",
            "sound_speed_m_s": "1000",
            "beta_m_1_s_1": "0.00000000002",
            "period_s": "1000",
            "amplitude_efold_s": "2000",
            "delta_H_m": "25",
            "boundary_distance_m": "5000",
        }
        result = calculate(row)
        d = result["diagnostics"]
        f = 2 * EARTH_OMEGA_S_1 * math.sin(math.radians(30))
        self.assertEqual(result["f_source"], "earth_latitude")
        self.assertEqual(result["reported_input_uncertainties"]["U_unc_m_s"], 0.1)
        self.assertAlmostEqual(d["aspect_ratio_H_over_L"], 0.01)
        self.assertAlmostEqual(d["rossby_U_over_fL"], 2 / (f * 10000))
        self.assertAlmostEqual(d["surface_froude_U_over_sqrt_gH"], 2 / math.sqrt(981))
        self.assertAlmostEqual(d["gradient_richardson_N2_over_shear2"], 4)
        self.assertAlmostEqual(d["fractional_topographic_relief"], 0.25)
        self.assertAlmostEqual(d["boundary_proximity_distance_over_L"], 0.5)
        self.assertAlmostEqual(d["amplitude_memory_pi_tau_over_P"], 2 * math.pi)
        self.assertAlmostEqual(
            d["equatorial_deformation_radius_m"], math.sqrt(1 / 0.00000000002)
        )
        self.assertAlmostEqual(d["signed_fractional_topographic_relief"], 0.25)

    def test_supplied_planetary_f_is_not_overridden(self):
        result = calculate(
            {
                "central_body": "jupiter",
                "latitude_deg": "30",
                "f_s_1": "0.0002",
                "U_m_s": "10",
                "L_m": "100000",
            }
        )
        self.assertEqual(result["f_source"], "supplied")
        self.assertAlmostEqual(result["diagnostics"]["rossby_U_over_fL"], 0.5)

    def test_non_earth_latitude_does_not_assume_rotation(self):
        result = calculate(
            {"central_body": "saturn", "latitude_deg": "30", "U_m_s": "10", "L_m": "100000"}
        )
        self.assertEqual(result["f_source"], "missing")
        self.assertIsNone(result["diagnostics"]["rossby_U_over_fL"])

    def test_blank_inputs_remain_blank(self):
        result = calculate({"case_id": "blank"})
        self.assertTrue(all(value is None for value in result["diagnostics"].values()))

    def test_zero_shear_rejected(self):
        with self.assertRaisesRegex(ValueError, "shear_s_1"):
            calculate({"shear_s_1": "0", "N_s_1": "0.01"})

    def test_negative_scale_rejected(self):
        with self.assertRaisesRegex(ValueError, "L_m"):
            calculate({"L_m": "-2"})

    def test_invalid_latitude_rejected(self):
        with self.assertRaisesRegex(ValueError, "latitude_deg"):
            calculate({"central_body": "earth", "latitude_deg": "95"})

    def test_signed_relief_preserves_shoaling_direction(self):
        result = calculate({"H_m": "100", "delta_H_m": "-20"})
        diagnostics = result["diagnostics"]
        self.assertAlmostEqual(diagnostics["signed_fractional_topographic_relief"], -0.2)
        self.assertAlmostEqual(diagnostics["fractional_topographic_relief"], 0.2)


if __name__ == "__main__":
    unittest.main()
