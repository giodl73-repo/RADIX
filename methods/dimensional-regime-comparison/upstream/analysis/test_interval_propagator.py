import unittest

from interval_propagator import propagate


class IntervalPropagatorTests(unittest.TestCase):
    def test_rossby_corner_envelope(self):
        result = propagate({
            "case_id": "bounded",
            "f_s_1": "0.001",
            "f_unc_s_1": "0.0001",
            "U_m_s": "2",
            "U_unc_m_s": "0.2",
            "L_m": "1000",
            "L_unc_m": "100",
        })
        envelope = result["envelopes"]["rossby_U_over_fL"]
        self.assertAlmostEqual(envelope["central"], 2.0)
        self.assertAlmostEqual(envelope["lower"], 1.8 / (0.0011 * 1100))
        self.assertAlmostEqual(envelope["upper"], 2.2 / (0.0009 * 900))
        self.assertEqual(
            envelope["bounded_inputs"], ["U_m_s", "f_s_1", "L_m"]
        )

    def test_uncertainty_without_value_rejected(self):
        with self.assertRaisesRegex(ValueError, "without wave_speed_m_s"):
            propagate({"wave_speed_unc_m_s": "0.1"})

    def test_denominator_crossing_zero_rejected(self):
        with self.assertRaisesRegex(ValueError, "cross zero"):
            propagate({"f_s_1": "0.001", "f_unc_s_1": "0.002"})

    def test_missing_uncertainty_is_explicitly_fixed(self):
        result = propagate({"H_m": "100", "L_m": "1000", "H_unc_m": "5"})
        envelope = result["envelopes"]["aspect_ratio_H_over_L"]
        self.assertEqual(envelope["bounded_inputs"], ["H_m"])
        self.assertEqual(envelope["fixed_inputs"], ["L_m"])


if __name__ == "__main__":
    unittest.main()
