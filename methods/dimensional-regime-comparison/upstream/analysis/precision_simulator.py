#!/usr/bin/env python3
"""Plan precision for the P01 paired, stratum-standardized contrast.

Each anchor comparison contributes +1 when only the physics-selected target
transfers, -1 when only the morphology-selected target transfers, and 0 when
the arms agree. Planning scenarios therefore specify the two discordant-event
rates directly. This avoids inventing marginal success rates or a correlation.

The reported interval is an oracle planning interval based on assumed scenario
variance. It is not the final small-sample inferential procedure.
"""

from __future__ import annotations

import argparse
import json
import math
import random
from pathlib import Path
from statistics import NormalDist
from typing import Mapping, Sequence


Z_975 = NormalDist().inv_cdf(0.975)


def normalize_weights(weights: Sequence[float]) -> list[float]:
    if not weights or any(not math.isfinite(value) or value < 0 for value in weights):
        raise ValueError("weights must be finite, nonnegative, and nonempty")
    total = sum(weights)
    if total <= 0:
        raise ValueError("at least one weight must be positive")
    return [value / total for value in weights]


def validate_scenario(
    pairs: Sequence[int], physics_only: Sequence[float], morphology_only: Sequence[float], weights: Sequence[float]
) -> None:
    lengths = {len(pairs), len(physics_only), len(morphology_only), len(weights)}
    if len(lengths) != 1 or not pairs:
        raise ValueError("pairs, discordant rates, and weights must have equal nonzero length")
    if any(isinstance(value, bool) or int(value) != value or value < 2 for value in pairs):
        raise ValueError("each stratum needs at least two integer pairs")
    for index, (p_only, m_only) in enumerate(zip(physics_only, morphology_only)):
        if not all(math.isfinite(value) and 0 <= value <= 1 for value in (p_only, m_only)):
            raise ValueError(f"stratum {index}: discordant rates must be in [0, 1]")
        if p_only + m_only > 1:
            raise ValueError(f"stratum {index}: discordant rates cannot sum above 1")


def quantile(sorted_values: Sequence[float], probability: float) -> float:
    if not sorted_values:
        raise ValueError("cannot take a quantile of an empty sequence")
    position = probability * (len(sorted_values) - 1)
    lower = math.floor(position)
    upper = math.ceil(position)
    if lower == upper:
        return sorted_values[lower]
    fraction = position - lower
    return sorted_values[lower] * (1 - fraction) + sorted_values[upper] * fraction


def planning_metrics(
    pairs: Sequence[int],
    physics_only: Sequence[float],
    morphology_only: Sequence[float],
    weights: Sequence[float],
) -> dict[str, object]:
    normalized = normalize_weights(weights)
    validate_scenario(pairs, physics_only, morphology_only, normalized)
    stratum_effects = [p_only - m_only for p_only, m_only in zip(physics_only, morphology_only)]
    stratum_variances = [
        p_only + m_only - (p_only - m_only) ** 2
        for p_only, m_only in zip(physics_only, morphology_only)
    ]
    expected_effect = sum(weight * effect for weight, effect in zip(normalized, stratum_effects))
    variance = sum(
        weight**2 * stratum_variance / count
        for weight, stratum_variance, count in zip(normalized, stratum_variances, pairs)
    )
    standard_error = math.sqrt(variance)
    half_width = Z_975 * standard_error
    if standard_error == 0:
        normal_power = 1.0 if expected_effect > 0 else 0.0
    else:
        normal_power = NormalDist().cdf(expected_effect / standard_error - Z_975)
    return {
        "pair_count": sum(pairs),
        "pairs_per_stratum": list(pairs),
        "normalized_weights": normalized,
        "stratum_effects": stratum_effects,
        "expected_effect": expected_effect,
        "expected_effect_percentage_points": 100 * expected_effect,
        "oracle_standard_error": standard_error,
        "oracle_95_half_width": half_width,
        "oracle_95_width_percentage_points": 200 * half_width,
        "normal_approx_directional_power": normal_power,
    }


def minimum_equal_allocation_for_power(
    physics_only: Sequence[float],
    morphology_only: Sequence[float],
    weights: Sequence[float],
    target_power: float = 0.8,
    max_pairs_per_stratum: int = 10000,
) -> dict[str, object] | None:
    if not 0 < target_power < 1:
        raise ValueError("target_power must be between 0 and 1")
    for count in range(2, max_pairs_per_stratum + 1):
        metrics = planning_metrics(
            [count] * len(weights), physics_only, morphology_only, weights
        )
        if metrics["expected_effect"] <= 0:
            return None
        if metrics["normal_approx_directional_power"] >= target_power:
            return {
                "target_power": target_power,
                "pairs_per_stratum": count,
                "total_pairs": count * len(weights),
                "normal_approx_directional_power": metrics[
                    "normal_approx_directional_power"
                ],
                "oracle_95_width_percentage_points": metrics[
                    "oracle_95_width_percentage_points"
                ],
            }
    return None


def simulate_scenario(
    pairs: Sequence[int],
    physics_only: Sequence[float],
    morphology_only: Sequence[float],
    weights: Sequence[float],
    trials: int,
    seed: int,
) -> dict[str, object]:
    if trials <= 0:
        raise ValueError("trials must be positive")
    metrics = planning_metrics(pairs, physics_only, morphology_only, weights)
    normalized = metrics["normalized_weights"]
    rng = random.Random(seed)
    estimates: list[float] = []
    for _ in range(trials):
        estimate = 0.0
        for count, p_only, m_only, weight in zip(
            pairs, physics_only, morphology_only, normalized
        ):
            difference_sum = 0
            for _ in range(count):
                draw = rng.random()
                if draw < p_only:
                    difference_sum += 1
                elif draw < p_only + m_only:
                    difference_sum -= 1
            estimate += weight * difference_sum / count
        estimates.append(estimate)
    estimates.sort()
    half_width = float(metrics["oracle_95_half_width"])
    metrics["simulation"] = {
        "trials": trials,
        "seed": seed,
        "estimate_q025": quantile(estimates, 0.025),
        "estimate_median": quantile(estimates, 0.5),
        "estimate_q975": quantile(estimates, 0.975),
        "probability_estimate_positive": sum(value > 0 for value in estimates) / trials,
        "probability_oracle_interval_excludes_zero_positive": sum(
            value - half_width > 0 for value in estimates
        )
        / trials,
    }
    return metrics


def run_suite(config: Mapping[str, object]) -> dict[str, object]:
    weights = [float(value) for value in config["weights"]]
    trials = int(config.get("trials", 50000))
    base_seed = int(config.get("seed", 0))
    results = []
    for index, raw in enumerate(config["scenarios"]):
        scenario = dict(raw)
        metrics = simulate_scenario(
            [int(value) for value in scenario["pairs_per_stratum"]],
            [float(value) for value in scenario["physics_only_rates"]],
            [float(value) for value in scenario["morphology_only_rates"]],
            weights,
            trials,
            base_seed + index,
        )
        metrics["equal_allocation_target_80_percent_power"] = (
            minimum_equal_allocation_for_power(
                [float(value) for value in scenario["physics_only_rates"]],
                [float(value) for value in scenario["morphology_only_rates"]],
                weights,
            )
        )
        results.append({"name": scenario["name"], **scenario, **metrics})
    return {
        "schema": "p01-precision-planning/v1",
        "planning_only": True,
        "interval_note": (
            "Oracle normal intervals use assumed discordance variance and are not the final "
            "registered small-sample procedure."
        ),
        "strata": config.get("strata", []),
        "scenario_count": len(results),
        "results": results,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("scenario_json", type=Path)
    parser.add_argument("output_json", type=Path)
    args = parser.parse_args()
    config = json.loads(args.scenario_json.read_text(encoding="utf-8"))
    payload = run_suite(config)
    args.output_json.parent.mkdir(parents=True, exist_ok=True)
    args.output_json.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
