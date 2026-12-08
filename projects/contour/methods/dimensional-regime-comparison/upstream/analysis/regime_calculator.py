#!/usr/bin/env python3
"""Calculate definition-preserving fluid-regime controls from a case CSV.

Blank inputs produce blank diagnostics. The calculator does not guess an
equivalent depth, reduced gravity, beta, viscosity, damping time, or planetary
rotation rate. It derives Coriolis frequency from latitude only when the row
explicitly identifies Earth as the central body.
"""

from __future__ import annotations

import argparse
import csv
import json
import math
from pathlib import Path
from typing import Dict, Iterable, Mapping, Optional

EARTH_OMEGA_S_1 = 7.2921159e-5


def number(row: Mapping[str, str], key: str) -> Optional[float]:
    value = row.get(key, "").strip()
    if not value:
        return None
    parsed = float(value)
    if not math.isfinite(parsed):
        raise ValueError(f"{key} must be finite")
    return parsed


def positive(value: Optional[float], key: str) -> Optional[float]:
    if value is not None and value <= 0:
        raise ValueError(f"{key} must be positive")
    return value


def coriolis(row: Mapping[str, str]) -> tuple[Optional[float], str]:
    supplied = number(row, "f_s_1")
    if supplied is not None:
        return supplied, "supplied"
    latitude = number(row, "latitude_deg")
    body = row.get("central_body", "").strip().lower()
    if latitude is not None and not -90 <= latitude <= 90:
        raise ValueError("latitude_deg must be between -90 and 90")
    if latitude is not None and body == "earth":
        return 2 * EARTH_OMEGA_S_1 * math.sin(math.radians(latitude)), "earth_latitude"
    return None, "missing"


def calculate(row: Mapping[str, str]) -> Dict[str, object]:
    u = positive(number(row, "U_m_s"), "U_m_s")
    length = positive(number(row, "L_m"), "L_m")
    depth = positive(number(row, "H_m"), "H_m")
    gravity = positive(number(row, "g_m_s2"), "g_m_s2")
    reduced_gravity = positive(number(row, "g_prime_m_s2"), "g_prime_m_s2")
    buoyancy_frequency = positive(number(row, "N_s_1"), "N_s_1")
    shear = number(row, "shear_s_1")
    viscosity = positive(number(row, "nu_m2_s"), "nu_m2_s")
    wave_speed = positive(number(row, "wave_speed_m_s"), "wave_speed_m_s")
    sound_speed = positive(number(row, "sound_speed_m_s"), "sound_speed_m_s")
    beta = number(row, "beta_m_1_s_1")
    period = positive(number(row, "period_s"), "period_s")
    decay = positive(number(row, "amplitude_efold_s"), "amplitude_efold_s")
    relief = number(row, "delta_H_m")
    boundary_distance = number(row, "boundary_distance_m")
    f, f_source = coriolis(row)

    if shear == 0:
        raise ValueError("shear_s_1 must be nonzero when supplied")
    if beta == 0:
        raise ValueError("beta_m_1_s_1 must be nonzero when supplied")
    if boundary_distance is not None and boundary_distance < 0:
        raise ValueError("boundary_distance_m must be nonnegative")

    diagnostics: Dict[str, Optional[float]] = {
        "aspect_ratio_H_over_L": depth / length if depth and length else None,
        "rossby_U_over_fL": u / (abs(f) * length) if u and f and length else None,
        "surface_froude_U_over_sqrt_gH": u / math.sqrt(gravity * depth)
        if u and gravity and depth
        else None,
        "reduced_gravity_froude": u / math.sqrt(reduced_gravity * depth)
        if u and reduced_gravity and depth
        else None,
        "deformation_radius_m": wave_speed / abs(f) if wave_speed and f else None,
        "equatorial_deformation_radius_m": math.sqrt(wave_speed / abs(beta))
        if wave_speed and beta
        else None,
        "burger_Ld2_over_L2": (wave_speed / (abs(f) * length)) ** 2
        if wave_speed and f and length
        else None,
        "gradient_richardson_N2_over_shear2": (buoyancy_frequency / shear) ** 2
        if buoyancy_frequency and shear
        else None,
        "reynolds_UL_over_nu": u * length / viscosity if u and length and viscosity else None,
        "rhines_scale_m": math.sqrt(u / abs(beta)) if u and beta else None,
        "rhines_ratio_L_over_Lbeta": length / math.sqrt(u / abs(beta))
        if u and beta and length
        else None,
        "mach_U_over_sound_speed": u / sound_speed if u and sound_speed else None,
        "amplitude_memory_pi_tau_over_P": math.pi * decay / period
        if decay and period
        else None,
        "signed_fractional_topographic_relief": relief / depth
        if relief is not None and depth
        else None,
        "fractional_topographic_relief": abs(relief) / depth if relief is not None and depth else None,
        "boundary_proximity_distance_over_L": boundary_distance / length
        if boundary_distance is not None and length
        else None,
    }

    return {
        "case_id": row.get("case_id", "").strip(),
        "setting": row.get("setting", "").strip(),
        "central_body": row.get("central_body", "").strip(),
        "feature": row.get("feature", "").strip(),
        "epoch": row.get("epoch", "").strip(),
        "model_family": row.get("model_family", "").strip(),
        "source_id": row.get("source_id", "").strip(),
        "f_s_1_used": f,
        "f_source": f_source,
        "diagnostics": diagnostics,
        "definitions": {
            "U": row.get("U_definition", "").strip(),
            "L": row.get("L_definition", "").strip(),
            "H": row.get("H_definition", "").strip(),
            "wave_speed": row.get("wave_speed_definition", "").strip(),
        },
        "reported_input_uncertainties": {
            key: number(row, key)
            for key in (
                "U_unc_m_s",
                "L_unc_m",
                "H_unc_m",
                "f_unc_s_1",
                "beta_unc_m_1_s_1",
                "g_prime_unc_m_s2",
                "N_unc_s_1",
                "shear_unc_s_1",
                "wave_speed_unc_m_s",
                "period_unc_s",
                "amplitude_efold_unc_s",
                "delta_H_unc_m",
                "boundary_distance_unc_m",
            )
        },
    }


def calculate_rows(rows: Iterable[Mapping[str, str]]) -> list[Dict[str, object]]:
    results = []
    for index, row in enumerate(rows, start=2):
        try:
            result = calculate(row)
        except ValueError as exc:
            case = row.get("case_id", "") or f"CSV line {index}"
            raise ValueError(f"{case}: {exc}") from exc
        results.append(result)
    return results


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input_csv", type=Path)
    parser.add_argument("output_json", type=Path)
    args = parser.parse_args()

    with args.input_csv.open(newline="", encoding="utf-8-sig") as handle:
        results = calculate_rows(csv.DictReader(handle))

    payload = {
        "schema": "fluid-regime-controls/v2",
        "case_count": len(results),
        "cases": results,
    }
    args.output_json.parent.mkdir(parents=True, exist_ok=True)
    args.output_json.write_text(json.dumps(payload, indent=2, sort_keys=True) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
