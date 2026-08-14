#!/usr/bin/env python3
"""Propagate declared input half-widths into conservative diagnostic envelopes.

The output is an axis-aligned corner envelope, not a confidence interval.
Every supplied ``*_unc_*`` value is interpreted as a symmetric half-width
around its dimensional input. Inputs without a supplied half-width are held
fixed and explicitly reported as such.
"""

from __future__ import annotations

import argparse
import csv
import itertools
import json
import math
from pathlib import Path
from typing import Dict, Iterable, Mapping

from regime_calculator import calculate, number


UNCERTAINTY_FIELDS = {
    "U_m_s": "U_unc_m_s",
    "L_m": "L_unc_m",
    "H_m": "H_unc_m",
    "f_s_1": "f_unc_s_1",
    "beta_m_1_s_1": "beta_unc_m_1_s_1",
    "g_prime_m_s2": "g_prime_unc_m_s2",
    "N_s_1": "N_unc_s_1",
    "shear_s_1": "shear_unc_s_1",
    "wave_speed_m_s": "wave_speed_unc_m_s",
    "period_s": "period_unc_s",
    "amplitude_efold_s": "amplitude_efold_unc_s",
    "delta_H_m": "delta_H_unc_m",
    "boundary_distance_m": "boundary_distance_unc_m",
}

POSITIVE_FIELDS = {
    "U_m_s", "L_m", "H_m", "g_prime_m_s2", "N_s_1",
    "wave_speed_m_s", "period_s", "amplitude_efold_s",
}

NONNEGATIVE_FIELDS = {"boundary_distance_m"}
NONZERO_FIELDS = {"f_s_1", "beta_m_1_s_1", "shear_s_1"}

DIAGNOSTIC_DEPENDENCIES = {
    "aspect_ratio_H_over_L": ("H_m", "L_m"),
    "rossby_U_over_fL": ("U_m_s", "f_s_1", "L_m"),
    "surface_froude_U_over_sqrt_gH": ("U_m_s", "g_m_s2", "H_m"),
    "reduced_gravity_froude": ("U_m_s", "g_prime_m_s2", "H_m"),
    "deformation_radius_m": ("wave_speed_m_s", "f_s_1"),
    "equatorial_deformation_radius_m": ("wave_speed_m_s", "beta_m_1_s_1"),
    "burger_Ld2_over_L2": ("wave_speed_m_s", "f_s_1", "L_m"),
    "gradient_richardson_N2_over_shear2": ("N_s_1", "shear_s_1"),
    "reynolds_UL_over_nu": ("U_m_s", "L_m", "nu_m2_s"),
    "rhines_scale_m": ("U_m_s", "beta_m_1_s_1"),
    "rhines_ratio_L_over_Lbeta": ("L_m", "U_m_s", "beta_m_1_s_1"),
    "mach_U_over_sound_speed": ("U_m_s", "sound_speed_m_s"),
    "amplitude_memory_pi_tau_over_P": ("amplitude_efold_s", "period_s"),
    "signed_fractional_topographic_relief": ("delta_H_m", "H_m"),
    "fractional_topographic_relief": ("delta_H_m", "H_m"),
    "boundary_proximity_distance_over_L": ("boundary_distance_m", "L_m"),
}


def _bounds(row: Mapping[str, str], central: Mapping[str, object]) -> Dict[str, tuple[float, float]]:
    bounds: Dict[str, tuple[float, float]] = {}
    for value_field, uncertainty_field in UNCERTAINTY_FIELDS.items():
        uncertainty = number(row, uncertainty_field)
        if uncertainty is None:
            continue
        if uncertainty < 0:
            raise ValueError(f"{uncertainty_field} must be nonnegative")
        value = number(row, value_field)
        if value_field == "f_s_1" and value is None:
            value = central["f_s_1_used"]  # type: ignore[assignment]
        if value is None:
            raise ValueError(f"{uncertainty_field} supplied without {value_field}")
        lower, upper = value - uncertainty, value + uncertainty
        if value_field in POSITIVE_FIELDS and lower <= 0:
            raise ValueError(f"{uncertainty_field} makes {value_field} nonpositive")
        if value_field in NONNEGATIVE_FIELDS and lower < 0:
            raise ValueError(f"{uncertainty_field} makes {value_field} negative")
        if value_field in NONZERO_FIELDS and lower <= 0 <= upper:
            raise ValueError(f"{uncertainty_field} makes {value_field} cross zero")
        bounds[value_field] = (lower, upper)
    return bounds


def propagate(row: Mapping[str, str]) -> Dict[str, object]:
    central = calculate(row)
    bounds = _bounds(row, central)
    normalized = dict(row)
    if number(normalized, "f_s_1") is None and central["f_s_1_used"] is not None:
        normalized["f_s_1"] = str(central["f_s_1_used"])

    envelopes: Dict[str, object] = {}
    for diagnostic, central_value in central["diagnostics"].items():  # type: ignore[union-attr]
        if central_value is None:
            envelopes[diagnostic] = None
            continue
        dependencies = DIAGNOSTIC_DEPENDENCIES[diagnostic]
        varied = [field for field in dependencies if field in bounds]
        fixed = [field for field in dependencies if field not in bounds and number(normalized, field) is not None]
        values = []
        choices = [bounds[field] for field in varied]
        for corner in itertools.product(*choices) if choices else [()]:
            corner_row = dict(normalized)
            for field, value in zip(varied, corner):
                corner_row[field] = repr(value)
            result = calculate(corner_row)["diagnostics"][diagnostic]  # type: ignore[index]
            if result is None or not math.isfinite(result):
                raise ValueError(f"{diagnostic} is undefined within its input envelope")
            values.append(result)
        envelopes[diagnostic] = {
            "central": central_value,
            "lower": min(values),
            "upper": max(values),
            "bounded_inputs": varied,
            "fixed_inputs": fixed,
        }

    return {
        "case_id": central["case_id"],
        "method": "axis_aligned_symmetric_half_width_corner_envelope",
        "probabilistic_interpretation": None,
        "envelopes": envelopes,
    }


def propagate_rows(rows: Iterable[Mapping[str, str]]) -> list[Dict[str, object]]:
    results = []
    for index, row in enumerate(rows, start=2):
        try:
            results.append(propagate(row))
        except ValueError as exc:
            case = row.get("case_id", "") or f"CSV line {index}"
            raise ValueError(f"{case}: {exc}") from exc
    return results


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input_csv", type=Path)
    parser.add_argument("output_json", type=Path)
    args = parser.parse_args()
    with args.input_csv.open(newline="", encoding="utf-8-sig") as handle:
        cases = propagate_rows(csv.DictReader(handle))
    payload = {
        "schema": "fluid-regime-interval-envelopes/v1",
        "case_count": len(cases),
        "cases": cases,
    }
    args.output_json.parent.mkdir(parents=True, exist_ok=True)
    args.output_json.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
