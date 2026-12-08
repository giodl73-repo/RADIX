import csv
import tempfile
import unittest
from pathlib import Path

from registry_validator import RegistryError, validate_intake, validate_registry


CASE_FIELDS = [
    "case_id", "registry_stage", "setting", "feature_name", "mechanism_stratum", "epoch_start",
    "epoch_end", "spatial_scale_m", "vertical_support", "dimensional_receipt_id",
    "source_id", "source_url", "retrieval_date", "file_hash", "evidence_stratum",
    "observed_quantity", "observation_operator", "spatial_kernel_m", "vertical_kernel",
    "temporal_cadence_s", "baseline_s", "uncertainty_definition", "detection_threshold",
    "datum", "bathymetry_source", "bathymetry_effective_resolution_m", "model_family",
    "retained_terms", "neglected_terms", "boundary_conditions", "forcing_class",
    "event_cluster_id", "site_cluster_id", "archive_cluster_id", "model_cluster_id",
    "forcing_cluster_id", "pipeline_cluster_id", "research_group_cluster_id",
    "observation_eligible", "eligibility_reason_code", "eligibility_reviewer",
    "freeze_version", "notes",
]

PAIR_FIELDS = [
    "candidate_pair_id", "anchor_case_id", "target_case_id", "mechanism_stratum",
    "anchor_setting", "target_setting", "cross_system", "common_observation_eligible",
    "provenance_overlap", "independence_status", "independence_reason", "freeze_version",
    "notes",
]

SELECTION_FIELDS = [
    "selection_id", "candidate_pair_id", "selection_arm", "selector_version",
    "selector_score", "selector_threshold", "selection_rank", "selected", "tie_status",
    "target_reuse_status", "outcome_fields_sealed", "freeze_version", "notes",
]

DIAGNOSTIC_FIELDS = [
    "diagnostic_map_id", "mechanism_stratum", "source_consequence", "target_observable",
    "physical_meaning", "sign_convention", "timing_window", "spatial_support",
    "detection_threshold", "binary_success_rule", "binary_failure_rule", "unresolved_rule",
    "technical_failure_rule", "prohibited_substitutions", "principal_nulls", "map_version",
    "frozen_before_selection", "notes",
]


def write_csv(path, fields, rows):
    with path.open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def case(case_id, setting, stratum):
    row = {field: "x" for field in CASE_FIELDS}
    row.update(
        case_id=case_id,
        registry_stage="frozen",
        setting=setting,
        mechanism_stratum=stratum,
        evidence_stratum="observational",
        observation_eligible="true",
        vertical_kernel="surface-to-bottom" if setting == "ocean" else "not_applicable",
        bathymetry_source="survey" if stratum == "boundary_bathymetry" else "not_applicable",
        bathymetry_effective_resolution_m="100" if stratum == "boundary_bathymetry" else "not_applicable",
    )
    return row


class RegistryValidatorTests(unittest.TestCase):
    def build_registry(self, directory, sealed="true"):
        root = Path(directory)
        cases = root / "cases.csv"
        pairs = root / "pairs.csv"
        selections = root / "selections.csv"
        diagnostics = root / "diagnostics.csv"
        case_rows = [
            case("river-1", "river_estuary", "rotation_turning"),
            case("ocean-1", "ocean", "rotation_turning"),
        ]
        pair = {field: "x" for field in PAIR_FIELDS}
        pair.update(
            candidate_pair_id="pair-1",
            anchor_case_id="river-1",
            target_case_id="ocean-1",
            mechanism_stratum="rotation_turning",
            anchor_setting="river_estuary",
            target_setting="ocean",
            cross_system="true",
            common_observation_eligible="true",
        )
        selection = {field: "x" for field in SELECTION_FIELDS}
        selection.update(
            selection_id="sel-1",
            candidate_pair_id="pair-1",
            selection_arm="physics",
            selected="true",
            outcome_fields_sealed=sealed,
        )
        diagnostic_rows = []
        for stratum in ("rotation_turning", "gravity_hydraulic", "boundary_bathymetry"):
            row = {field: "x" for field in DIAGNOSTIC_FIELDS}
            row.update(
                diagnostic_map_id=f"map-{stratum}",
                mechanism_stratum=stratum,
                frozen_before_selection="true",
            )
            diagnostic_rows.append(row)
        write_csv(cases, CASE_FIELDS, case_rows)
        write_csv(pairs, PAIR_FIELDS, [pair])
        write_csv(selections, SELECTION_FIELDS, [selection])
        write_csv(diagnostics, DIAGNOSTIC_FIELDS, diagnostic_rows)
        return cases, pairs, selections, diagnostics

    def test_valid_registry(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = self.build_registry(directory)
            counts = validate_registry(*paths)
            self.assertEqual(counts["case_count"], 2)
            self.assertEqual(counts["diagnostic_map_count"], 3)

    def test_unsealed_outcomes_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = self.build_registry(directory, sealed="false")
            with self.assertRaisesRegex(RegistryError, "outcome_fields_sealed"):
                validate_registry(*paths)

    def test_same_system_pair_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = self.build_registry(directory)
            pairs_path = paths[1]
            with pairs_path.open(encoding="utf-8") as handle:
                rows = list(csv.DictReader(handle))
            rows[0]["target_setting"] = "river_estuary"
            write_csv(pairs_path, PAIR_FIELDS, rows)
            with self.assertRaisesRegex(RegistryError, "settings must differ"):
                validate_registry(*paths)

    def test_unknown_case_reference_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = self.build_registry(directory)
            pairs_path = paths[1]
            with pairs_path.open(encoding="utf-8") as handle:
                rows = list(csv.DictReader(handle))
            rows[0]["target_case_id"] = "missing"
            write_csv(pairs_path, PAIR_FIELDS, rows)
            with self.assertRaisesRegex(RegistryError, "unknown case"):
                validate_registry(*paths)

    def test_intake_accepts_explicit_pending_fields(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "intake.csv"
            row = case("river-1", "river_estuary", "rotation_turning")
            row.update(
                registry_stage="intake",
                file_hash="pending_retrieval_audit",
                uncertainty_definition="pending_metadata_audit",
                observation_eligible="false",
                eligibility_reason_code="PENDING_ARCHIVE_AUDIT",
            )
            write_csv(path, CASE_FIELDS, [row])
            self.assertEqual(validate_intake(path)["case_count"], 1)

    def test_frozen_rejects_pending_fields(self):
        with tempfile.TemporaryDirectory() as directory:
            paths = self.build_registry(directory)
            cases_path = paths[0]
            with cases_path.open(encoding="utf-8") as handle:
                rows = list(csv.DictReader(handle))
            rows[0]["file_hash"] = "pending_retrieval_audit"
            write_csv(cases_path, CASE_FIELDS, rows)
            with self.assertRaisesRegex(RegistryError, "contains placeholders"):
                validate_registry(*paths)

    def test_intake_cannot_claim_eligibility(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "intake.csv"
            row = case("river-1", "river_estuary", "rotation_turning")
            row["registry_stage"] = "intake"
            write_csv(path, CASE_FIELDS, [row])
            with self.assertRaisesRegex(RegistryError, "cannot be observation_eligible"):
                validate_intake(path)


if __name__ == "__main__":
    unittest.main()
