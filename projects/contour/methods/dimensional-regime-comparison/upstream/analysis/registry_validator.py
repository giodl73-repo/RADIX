#!/usr/bin/env python3
"""Validate P01 registry CSVs without interpreting held-out outcomes.

The validator checks structural and freeze-safety rules only. It deliberately
does not calculate selection scores, inspect outcome values, or decide whether
two cases share a mechanism.
"""

from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path
from typing import Iterable, Mapping, Sequence


MECHANISM_STRATA = {
    "rotation_turning",
    "gravity_hydraulic",
    "boundary_bathymetry",
}
SETTINGS = {"river_estuary", "large_lake", "ocean"}
EVIDENCE_STRATA = {"observational", "observation_constrained", "model_only"}
SELECTION_ARMS = {
    "physics",
    "morphology",
    "observation_quality",
    "domain_specific",
    "shuffled_control",
    "learned_balance",
}
BOOLEAN_VALUES = {"true", "false"}
REGISTRY_STAGES = {"intake", "frozen"}
PLACEHOLDER_PREFIXES = ("pending_", "unverified_", "unknown_")

CASE_REQUIRED = (
    "case_id",
    "registry_stage",
    "setting",
    "feature_name",
    "mechanism_stratum",
    "epoch_start",
    "epoch_end",
    "dimensional_receipt_id",
    "source_id",
    "source_url",
    "retrieval_date",
    "file_hash",
    "evidence_stratum",
    "observed_quantity",
    "observation_operator",
    "uncertainty_definition",
    "detection_threshold",
    "model_family",
    "retained_terms",
    "boundary_conditions",
    "forcing_class",
    "observation_eligible",
    "eligibility_reason_code",
    "freeze_version",
)

PAIR_REQUIRED = (
    "candidate_pair_id",
    "anchor_case_id",
    "target_case_id",
    "mechanism_stratum",
    "anchor_setting",
    "target_setting",
    "cross_system",
    "common_observation_eligible",
    "provenance_overlap",
    "independence_status",
    "freeze_version",
)

SELECTION_REQUIRED = (
    "selection_id",
    "candidate_pair_id",
    "selection_arm",
    "selector_version",
    "selection_rank",
    "selected",
    "outcome_fields_sealed",
    "freeze_version",
)

DIAGNOSTIC_REQUIRED = (
    "diagnostic_map_id",
    "mechanism_stratum",
    "source_consequence",
    "target_observable",
    "physical_meaning",
    "sign_convention",
    "timing_window",
    "spatial_support",
    "detection_threshold",
    "binary_success_rule",
    "binary_failure_rule",
    "unresolved_rule",
    "technical_failure_rule",
    "prohibited_substitutions",
    "principal_nulls",
    "map_version",
    "frozen_before_selection",
)


class RegistryError(ValueError):
    """Raised for a registry contract violation."""


def _value(row: Mapping[str, str], field: str) -> str:
    return (row.get(field) or "").strip()


def _require_headers(headers: Sequence[str] | None, required: Sequence[str], label: str) -> None:
    present = set(headers or ())
    missing = [field for field in required if field not in present]
    if missing:
        raise RegistryError(f"{label}: missing columns: {', '.join(missing)}")


def _require_values(row: Mapping[str, str], required: Sequence[str], label: str) -> None:
    missing = [field for field in required if not _value(row, field)]
    if missing:
        raise RegistryError(f"{label}: blank required fields: {', '.join(missing)}")


def _enum(value: str, allowed: set[str], field: str, label: str) -> None:
    if value not in allowed:
        raise RegistryError(
            f"{label}: {field}={value!r} must be one of {', '.join(sorted(allowed))}"
        )


def _bool(value: str, field: str, label: str) -> None:
    _enum(value.lower(), BOOLEAN_VALUES, field, label)


def _unique(rows: Iterable[Mapping[str, str]], field: str, label: str) -> None:
    seen: set[str] = set()
    for line, row in enumerate(rows, start=2):
        value = _value(row, field)
        if value in seen:
            raise RegistryError(f"{label} line {line}: duplicate {field}={value!r}")
        seen.add(value)


def _placeholder(value: str) -> bool:
    return value.lower().startswith(PLACEHOLDER_PREFIXES)


def validate_cases(
    rows: list[Mapping[str, str]],
    headers: Sequence[str] | None,
    expected_stage: str = "frozen",
) -> set[str]:
    _require_headers(headers, CASE_REQUIRED, "cases")
    _unique(rows, "case_id", "cases")
    case_ids: set[str] = set()
    for line, row in enumerate(rows, start=2):
        label = f"cases line {line}"
        _require_values(row, CASE_REQUIRED, label)
        case_id = _value(row, "case_id")
        case_ids.add(case_id)
        stage = _value(row, "registry_stage")
        _enum(stage, REGISTRY_STAGES, "registry_stage", label)
        if stage != expected_stage:
            raise RegistryError(
                f"{label}: registry_stage={stage!r} does not match expected stage {expected_stage!r}"
            )
        _enum(_value(row, "setting"), SETTINGS, "setting", label)
        _enum(_value(row, "mechanism_stratum"), MECHANISM_STRATA, "mechanism_stratum", label)
        _enum(_value(row, "evidence_stratum"), EVIDENCE_STRATA, "evidence_stratum", label)
        _bool(_value(row, "observation_eligible"), "observation_eligible", label)
        if stage == "intake" and _value(row, "observation_eligible").lower() != "false":
            raise RegistryError(f"{label}: intake rows cannot be observation_eligible=true")
        if stage == "frozen":
            placeholders = [
                field for field in CASE_REQUIRED if _placeholder(_value(row, field))
            ]
            if placeholders:
                raise RegistryError(
                    f"{label}: frozen row contains placeholders: {', '.join(placeholders)}"
                )
        if _value(row, "setting") == "ocean" and not _value(row, "vertical_kernel"):
            raise RegistryError(f"{label}: ocean case requires vertical_kernel")
        if _value(row, "mechanism_stratum") == "boundary_bathymetry":
            if not _value(row, "bathymetry_source"):
                raise RegistryError(f"{label}: boundary_bathymetry requires bathymetry_source")
            if not _value(row, "bathymetry_effective_resolution_m"):
                raise RegistryError(
                    f"{label}: boundary_bathymetry requires bathymetry_effective_resolution_m"
                )
    return case_ids


def validate_pairs(
    rows: list[Mapping[str, str]], headers: Sequence[str] | None, case_ids: set[str]
) -> set[str]:
    _require_headers(headers, PAIR_REQUIRED, "pairs")
    _unique(rows, "candidate_pair_id", "pairs")
    pair_ids: set[str] = set()
    for line, row in enumerate(rows, start=2):
        label = f"pairs line {line}"
        _require_values(row, PAIR_REQUIRED, label)
        pair_id = _value(row, "candidate_pair_id")
        pair_ids.add(pair_id)
        anchor = _value(row, "anchor_case_id")
        target = _value(row, "target_case_id")
        if anchor == target:
            raise RegistryError(f"{label}: anchor_case_id and target_case_id must differ")
        if anchor not in case_ids or target not in case_ids:
            raise RegistryError(f"{label}: pair references an unknown case")
        _enum(_value(row, "mechanism_stratum"), MECHANISM_STRATA, "mechanism_stratum", label)
        _enum(_value(row, "anchor_setting"), SETTINGS, "anchor_setting", label)
        _enum(_value(row, "target_setting"), SETTINGS, "target_setting", label)
        _bool(_value(row, "cross_system"), "cross_system", label)
        _bool(
            _value(row, "common_observation_eligible"),
            "common_observation_eligible",
            label,
        )
        if _value(row, "anchor_setting") == _value(row, "target_setting"):
            raise RegistryError(f"{label}: anchor and target settings must differ")
        if _value(row, "cross_system").lower() != "true":
            raise RegistryError(f"{label}: P01 candidate pairs must be cross_system=true")
    return pair_ids


def validate_selections(
    rows: list[Mapping[str, str]], headers: Sequence[str] | None, pair_ids: set[str]
) -> None:
    _require_headers(headers, SELECTION_REQUIRED, "selections")
    _unique(rows, "selection_id", "selections")
    for line, row in enumerate(rows, start=2):
        label = f"selections line {line}"
        _require_values(row, SELECTION_REQUIRED, label)
        if _value(row, "candidate_pair_id") not in pair_ids:
            raise RegistryError(f"{label}: selection references an unknown candidate pair")
        _enum(_value(row, "selection_arm"), SELECTION_ARMS, "selection_arm", label)
        _bool(_value(row, "selected"), "selected", label)
        _bool(_value(row, "outcome_fields_sealed"), "outcome_fields_sealed", label)
        if _value(row, "outcome_fields_sealed").lower() != "true":
            raise RegistryError(f"{label}: outcome_fields_sealed must remain true at selection")


def validate_diagnostics(
    rows: list[Mapping[str, str]], headers: Sequence[str] | None
) -> None:
    _require_headers(headers, DIAGNOSTIC_REQUIRED, "diagnostics")
    _unique(rows, "diagnostic_map_id", "diagnostics")
    strata: set[str] = set()
    for line, row in enumerate(rows, start=2):
        label = f"diagnostics line {line}"
        _require_values(row, DIAGNOSTIC_REQUIRED, label)
        stratum = _value(row, "mechanism_stratum")
        _enum(stratum, MECHANISM_STRATA, "mechanism_stratum", label)
        if stratum in strata:
            raise RegistryError(f"{label}: only one frozen map is allowed per mechanism stratum")
        strata.add(stratum)
        _bool(_value(row, "frozen_before_selection"), "frozen_before_selection", label)
        if _value(row, "frozen_before_selection").lower() != "true":
            raise RegistryError(f"{label}: frozen_before_selection must be true")
    missing = MECHANISM_STRATA - strata
    if missing:
        raise RegistryError(f"diagnostics: missing maps for {', '.join(sorted(missing))}")


def read_csv(path: Path) -> tuple[list[dict[str, str]], list[str] | None]:
    with path.open(newline="", encoding="utf-8-sig") as handle:
        reader = csv.DictReader(handle)
        return list(reader), reader.fieldnames


def validate_registry(cases: Path, pairs: Path, selections: Path, diagnostics: Path) -> dict[str, int]:
    case_rows, case_headers = read_csv(cases)
    pair_rows, pair_headers = read_csv(pairs)
    selection_rows, selection_headers = read_csv(selections)
    diagnostic_rows, diagnostic_headers = read_csv(diagnostics)
    case_ids = validate_cases(case_rows, case_headers)
    pair_ids = validate_pairs(pair_rows, pair_headers, case_ids)
    validate_selections(selection_rows, selection_headers, pair_ids)
    validate_diagnostics(diagnostic_rows, diagnostic_headers)
    return {
        "case_count": len(case_rows),
        "candidate_pair_count": len(pair_rows),
        "selection_count": len(selection_rows),
        "diagnostic_map_count": len(diagnostic_rows),
    }


def validate_intake(cases: Path) -> dict[str, int]:
    case_rows, case_headers = read_csv(cases)
    validate_cases(case_rows, case_headers, expected_stage="intake")
    return {"case_count": len(case_rows)}


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--stage", choices=sorted(REGISTRY_STAGES), default="frozen")
    parser.add_argument("--cases", type=Path, required=True)
    parser.add_argument("--pairs", type=Path)
    parser.add_argument("--selections", type=Path)
    parser.add_argument("--diagnostics", type=Path)
    args = parser.parse_args()
    try:
        if args.stage == "intake":
            counts = validate_intake(args.cases)
        else:
            missing = [
                name for name in ("pairs", "selections", "diagnostics")
                if getattr(args, name) is None
            ]
            if missing:
                parser.error(f"frozen validation requires --{', --'.join(missing)}")
            counts = validate_registry(args.cases, args.pairs, args.selections, args.diagnostics)
    except RegistryError as exc:
        parser.error(str(exc))
    print(json.dumps({
        "schema": "p01-registry-validation/v1",
        "stage": args.stage,
        "valid": True,
        **counts,
    }, indent=2))


if __name__ == "__main__":
    main()
