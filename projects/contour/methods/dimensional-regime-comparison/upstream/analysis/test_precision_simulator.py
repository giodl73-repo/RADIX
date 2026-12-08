import unittest

from precision_simulator import (
    minimum_equal_allocation_for_power,
    planning_metrics,
    simulate_scenario,
)


class PrecisionSimulatorTests(unittest.TestCase):
    def test_expected_effect_uses_normalized_weights(self):
        metrics = planning_metrics(
            [4, 4, 4],
            [0.2, 0.3, 0.4],
            [0.1, 0.1, 0.1],
            [1, 1, 2],
        )
        self.assertAlmostEqual(metrics["expected_effect"], 0.225)
        self.assertAlmostEqual(sum(metrics["normalized_weights"]), 1.0)

    def test_larger_sample_reduces_oracle_width(self):
        small = planning_metrics([4, 4, 4], [0.3] * 3, [0.1] * 3, [1] * 3)
        large = planning_metrics([12, 12, 12], [0.3] * 3, [0.1] * 3, [1] * 3)
        self.assertLess(
            large["oracle_95_width_percentage_points"],
            small["oracle_95_width_percentage_points"],
        )

    def test_invalid_discordance_rejected(self):
        with self.assertRaisesRegex(ValueError, "sum above 1"):
            planning_metrics([4], [0.8], [0.3], [1])

    def test_simulation_is_deterministic(self):
        first = simulate_scenario([4, 4, 4], [0.3] * 3, [0.1] * 3, [1] * 3, 1000, 7)
        second = simulate_scenario([4, 4, 4], [0.3] * 3, [0.1] * 3, [1] * 3, 1000, 7)
        self.assertEqual(first["simulation"], second["simulation"])

    def test_positive_effect_has_positive_median(self):
        metrics = simulate_scenario([8, 8, 8], [0.4] * 3, [0.1] * 3, [1] * 3, 5000, 11)
        self.assertGreater(metrics["simulation"]["estimate_median"], 0)

    def test_equal_allocation_target_for_large_effect(self):
        target = minimum_equal_allocation_for_power([0.4] * 3, [0.1] * 3, [1] * 3)
        self.assertEqual(target["total_pairs"], 36)
        self.assertGreaterEqual(target["normal_approx_directional_power"], 0.8)

    def test_null_has_no_positive_power_target(self):
        target = minimum_equal_allocation_for_power([0.1] * 3, [0.1] * 3, [1] * 3)
        self.assertIsNone(target)


if __name__ == "__main__":
    unittest.main()
