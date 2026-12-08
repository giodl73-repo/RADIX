use squarebit::{
    determine_row_plane_report_acceptance, execute_row_plane_workload, planes_to_rows,
    row_plane_measurement_dominates, row_plane_noise_fraction, row_plane_workload_matrix,
    rows_to_planes, PackedNibbleState, RowPlaneBrightSpotDecision, RowPlaneExecutionCost,
    RowPlaneHostEnvironment, RowPlanePhaseOrientation, RowPlanePhaseSelectorFeatures,
    RowPlanePolicyMeasurement, RowPlaneRuntimeAcceptance, RowPlaneRuntimeDensity,
    RowPlaneRuntimeError, RowPlaneRuntimeMode, RowPlaneRuntimePolicy, RowPlaneRuntimeWorkload,
    RowPlaneWorkloadKey, RuntimeDistributionSummaryU64,
    ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES, ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
    ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES, ROW_PLANE_RUNTIME_ITEMS, ROW_PLANE_RUNTIME_ROW_BYTES,
};

fn fake_summary(median: u64, mad: u64) -> RuntimeDistributionSummaryU64 {
    RuntimeDistributionSummaryU64 {
        sample_count: 30,
        median,
        p5: median,
        p95: median,
        minimum: median,
        mad,
    }
}

fn fake_measurement(
    policy: RowPlaneRuntimePolicy,
    latency_median: u64,
    latency_mad: u64,
    resident_bytes: usize,
    peak_live_bytes: usize,
    conversion_bytes: usize,
) -> RowPlanePolicyMeasurement {
    RowPlanePolicyMeasurement {
        workload: RowPlaneWorkloadKey {
            density: RowPlaneRuntimeDensity::Medium,
            workload: RowPlaneRuntimeWorkload::PhaseShift,
            phase_length: 64,
        },
        policy,
        sample_count: 30,
        iterations_per_sample: 8,
        phase_count: 2,
        operations_per_call: 128,
        phase_orientations: vec![
            RowPlanePhaseOrientation::Row,
            RowPlanePhaseOrientation::Plane,
        ],
        preparation_ns_per_call: fake_summary(0, 0),
        conversion_ns_per_call: fake_summary(0, 0),
        total_latency_ns_per_call: fake_summary(latency_median * 128, latency_mad * 128),
        total_latency_ns_per_operation: fake_summary(latency_median, latency_mad),
        exact_cost: RowPlaneExecutionCost {
            phase_count: 2,
            operations_per_call: 128,
            row_operations: 64,
            plane_operations: 64,
            conversion_count: u64::from(conversion_bytes != 0),
            conversion_read_bytes: conversion_bytes / 2,
            conversion_write_bytes: conversion_bytes / 2,
            conversion_bytes,
            derived_plane_masks: 0,
            derived_row_reconstructions: 0,
            coherent_counterpart_writes: 0,
            resident_bytes,
            peak_live_bytes,
        },
        warmup_output_digest: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            .to_owned(),
        retained_output_digest: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
            .to_owned(),
    }
}

fn fake_host(release_profile: bool) -> RowPlaneHostEnvironment {
    RowPlaneHostEnvironment {
        target_triple: "x86_64-pc-windows-msvc".to_owned(),
        target_arch: "x86_64".to_owned(),
        target_os: "windows".to_owned(),
        target_env: "msvc".to_owned(),
        rustc_version: "rustc test".to_owned(),
        processor_identifier: "test cpu".to_owned(),
        available_parallelism: 1,
        logical_processor_count: 1,
        power_policy: "High performance".to_owned(),
        release_profile,
        thread_affinity_pinned: true,
        pinned_logical_core: Some(0),
    }
}

#[test]
fn nibble_and_plane_roundtrip_is_exact() {
    let mut rows = PackedNibbleState::new([0_u8; ROW_PLANE_RUNTIME_ROW_BYTES]);
    for item in 0..ROW_PLANE_RUNTIME_ITEMS {
        rows.set_item_value(item, [0_u8, 1, 3, 5, 9, 15][item % 6]);
    }
    let (planes, to_planes) = rows_to_planes(rows);
    let (roundtrip, to_rows) = planes_to_rows(planes);

    assert_eq!(roundtrip, rows);
    assert_eq!(
        to_planes.read_bytes,
        ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES
    );
    assert_eq!(
        to_planes.write_bytes,
        ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES
    );
    assert_eq!(
        to_planes.peak_live_bytes,
        ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES
    );
    assert_eq!(to_rows.read_bytes, ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES);
    assert_eq!(
        to_rows.write_bytes,
        ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES
    );
    assert_eq!(
        to_rows.peak_live_bytes,
        ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES
    );
}

#[test]
fn all_measured_policies_produce_identical_outputs() {
    for workload in row_plane_workload_matrix(RowPlaneRuntimeMode::AcceptedRelease) {
        let baseline = execute_row_plane_workload(workload, RowPlaneRuntimePolicy::FixedRow)
            .expect("fixed-row trace");
        for policy in [
            RowPlaneRuntimePolicy::FixedPlane,
            RowPlaneRuntimePolicy::EagerDual,
            RowPlaneRuntimePolicy::Selected,
        ] {
            let candidate = execute_row_plane_workload(workload, policy).expect("candidate trace");
            assert_eq!(
                candidate.final_rows, baseline.final_rows,
                "{workload:?} {policy:?}"
            );
            assert_eq!(
                candidate.output_digest, baseline.output_digest,
                "{workload:?} {policy:?}"
            );
        }
    }
}

#[test]
fn selector_only_uses_row_and_plane_counts() {
    let row_dominant = RowPlanePhaseSelectorFeatures {
        row_operation_count: 2,
        plane_operation_count: 1,
    };
    let same_counts_different_outcome = RowPlanePhaseSelectorFeatures {
        row_operation_count: 2,
        plane_operation_count: 1,
    };
    let balanced = RowPlanePhaseSelectorFeatures {
        row_operation_count: 3,
        plane_operation_count: 3,
    };

    assert_eq!(
        row_dominant.selected_orientation(),
        same_counts_different_outcome.selected_orientation()
    );
    assert_eq!(
        balanced.selected_orientation(),
        RowPlanePhaseOrientation::Row
    );
}

#[test]
fn eager_dual_runs_coherence_checks_and_charges_counterparts() {
    let trace = execute_row_plane_workload(
        RowPlaneWorkloadKey {
            density: RowPlaneRuntimeDensity::Medium,
            workload: RowPlaneRuntimeWorkload::PhaseShift,
            phase_length: 64,
        },
        RowPlaneRuntimePolicy::EagerDual,
    )
    .expect("eager-dual trace");

    assert_eq!(trace.eager_coherence_checks, trace.cost.phase_count);
    assert!(trace.cost.coherent_counterpart_writes > 0);
    assert_eq!(trace.cost.resident_bytes, 128);
    assert_eq!(trace.cost.peak_live_bytes, 128);
}

#[test]
fn malformed_phase_lengths_fail_closed() {
    assert!(execute_row_plane_workload(
        RowPlaneWorkloadKey {
            density: RowPlaneRuntimeDensity::Sparse,
            workload: RowPlaneRuntimeWorkload::RowLifecycle,
            phase_length: 2,
        },
        RowPlaneRuntimePolicy::FixedRow,
    )
    .is_err());
    assert!(execute_row_plane_workload(
        RowPlaneWorkloadKey {
            density: RowPlaneRuntimeDensity::Sparse,
            workload: RowPlaneRuntimeWorkload::PhaseShift,
            phase_length: 1,
        },
        RowPlaneRuntimePolicy::FixedRow,
    )
    .is_err());
    assert!(matches!(
        execute_row_plane_workload(
            RowPlaneWorkloadKey {
                density: RowPlaneRuntimeDensity::Sparse,
                workload: RowPlaneRuntimeWorkload::RowLifecycle,
                phase_length: 1,
            },
            RowPlaneRuntimePolicy::Oracle,
        ),
        Err(RowPlaneRuntimeError::OracleEvaluationOnly)
    ));
}

#[test]
fn noise_and_dominance_obey_combined_mad_and_byte_rules() {
    let fast = fake_measurement(RowPlaneRuntimePolicy::Selected, 100, 1, 64, 128, 128);
    let fixed_row = fake_measurement(RowPlaneRuntimePolicy::FixedRow, 120, 1, 64, 64, 0);
    let eager = fake_measurement(RowPlaneRuntimePolicy::EagerDual, 100, 1, 128, 128, 0);

    let noise = row_plane_noise_fraction(
        &fast.total_latency_ns_per_operation,
        &fixed_row.total_latency_ns_per_operation,
    )
    .expect("noise");
    assert!(noise >= 0.01);
    assert!(
        !row_plane_measurement_dominates(&fast, &fixed_row).expect("dominance"),
        "extra conversion bytes block dominance despite lower latency"
    );
    assert!(
        !row_plane_measurement_dominates(&fast, &eager).expect("dominance"),
        "equal latency but lower resident bytes should not bypass conversion strictness"
    );

    let better = fake_measurement(RowPlaneRuntimePolicy::Selected, 90, 1, 64, 64, 0);
    assert!(
        row_plane_measurement_dominates(&better, &fixed_row).expect("dominance"),
        "lower latency with no byte regressions should dominate"
    );
}

#[test]
fn synthetic_acceptance_holds_and_accepts_by_mode_release_and_second_process() {
    let decision = RowPlaneBrightSpotDecision {
        matrix_complete: true,
        selected_bright_spot: true,
        hold_reason: None,
        per_density: Vec::new(),
    };
    assert!(matches!(
        determine_row_plane_report_acceptance(
            RowPlaneRuntimeMode::QuickDiagnostic,
            &fake_host(true),
            &decision,
            false
        ),
        RowPlaneRuntimeAcceptance::Held { .. }
    ));
    assert!(matches!(
        determine_row_plane_report_acceptance(
            RowPlaneRuntimeMode::AcceptedRelease,
            &fake_host(false),
            &decision,
            false
        ),
        RowPlaneRuntimeAcceptance::Held { .. }
    ));
    assert!(matches!(
        determine_row_plane_report_acceptance(
            RowPlaneRuntimeMode::AcceptedRelease,
            &fake_host(true),
            &decision,
            true
        ),
        RowPlaneRuntimeAcceptance::Accepted
    ));
}
