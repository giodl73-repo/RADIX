#![allow(
    clippy::cast_precision_loss,
    clippy::float_cmp,
    clippy::too_many_arguments,
    clippy::too_many_lines
)]

use sha2::{Digest, Sha256};
use squarebit::{
    compare_kernel_measurements, determine_report_acceptance, evaluation_artifact_manifest,
    execute_kernel_once, generate_activation_vector, kernel_measurement_dominates,
    kernel_noise_fraction, pack_two_bit_ordinals, parse_sqk1_artifact, reference_owner_output,
    serialize_llm_kernel_bakeoff_report, write_sqk1_artifact, AxisAliasCheck,
    DistributionSummaryF64, DistributionSummaryU64, HostEnvironment, KernelBakeoffAcceptance,
    KernelBakeoffMode, KernelBakeoffReport, KernelCacheLane, KernelCaseDescriptor, KernelId,
    KernelMeasurement, KernelSimdBackend, KernelTimingMode, LlmKernelBakeoffError,
    MatchedAdditiveFinding, QuantizedKernelCase, Sqk1Artifact, Sqk1ArtifactId, Sqk1ArtifactRecord,
    Sqk1Lane, Sqk1RepresentationTag, Sqk1TargetValidation, Sqk1TensorTag,
};

fn hex_digest_bytes() -> [u8; 32] {
    let manifest = evaluation_artifact_manifest();
    let weights = manifest
        .into_iter()
        .find(|spec| spec.relative_path.ends_with("model.safetensors"))
        .expect("weights spec");
    let mut bytes = [0_u8; 32];
    for (index, chunk) in weights.expected_sha256.as_bytes().chunks(2).enumerate() {
        let text = std::str::from_utf8(chunk).expect("hex");
        bytes[index] = u8::from_str_radix(text, 16).expect("hex pair");
    }
    bytes
}

fn synthetic_group_metadata(representation: Sqk1RepresentationTag, group_index: usize) -> Vec<f32> {
    match representation {
        Sqk1RepresentationTag::UniformInt2 => vec![-1.0 + group_index as f32 * 0.1, 0.75],
        Sqk1RepresentationTag::UnrestrictedFourLevel => vec![-3.0, -1.0, 1.5, 4.0],
        Sqk1RepresentationTag::AdditiveFourLevel => {
            vec![1.0 + group_index as f32 * 0.05, 2.0, 0.5]
        }
    }
}

fn synthetic_case(
    representation: Sqk1RepresentationTag,
    rows: usize,
    columns: usize,
    group_size: usize,
) -> QuantizedKernelCase {
    let weight_count = rows * columns;
    let ordinals = (0..weight_count)
        .map(|index| [0_u8, 1, 2, 3][index % 4])
        .collect::<Vec<_>>();
    let packed_ordinals = pack_two_bit_ordinals(&ordinals).expect("pack ordinals");
    let groups_per_row = columns / group_size;
    let group_count = rows * groups_per_row;
    let mut metadata = Vec::new();
    for group_index in 0..group_count {
        metadata.extend_from_slice(&synthetic_group_metadata(representation, group_index));
    }
    let activations = (0..columns)
        .map(|index| (index as f32 - (columns / 2) as f32) / columns as f32)
        .collect::<Vec<_>>();
    QuantizedKernelCase {
        representation,
        rows,
        columns,
        group_size,
        packed_ordinals,
        metadata,
        activations,
    }
}

fn synthetic_canonical_artifact(artifact_id: Sqk1ArtifactId) -> Sqk1Artifact {
    let mut records = Vec::new();
    for tensor in Sqk1TensorTag::ALL {
        let weight_count = tensor.rows() * tensor.columns();
        for representation in Sqk1RepresentationTag::ALL {
            let ordinals = if artifact_id.lane == Sqk1Lane::Balanced {
                (0..weight_count)
                    .map(|index| [0_u8, 1, 2, 3][index % 4])
                    .collect::<Vec<_>>()
            } else {
                (0..weight_count)
                    .map(|index| [0_u8, 1, 2, 3][(index + 1) % 4])
                    .collect::<Vec<_>>()
            };
            let packed_ordinals = pack_two_bit_ordinals(&ordinals).expect("pack ordinals");
            let groups_per_row = tensor.columns() / artifact_id.group_size;
            let group_count = tensor.rows() * groups_per_row;
            let mut metadata = Vec::new();
            for group_index in 0..group_count {
                metadata.extend_from_slice(&synthetic_group_metadata(representation, group_index));
            }
            records.push(Sqk1ArtifactRecord {
                tensor,
                case: QuantizedKernelCase {
                    representation,
                    rows: tensor.rows(),
                    columns: tensor.columns(),
                    group_size: artifact_id.group_size,
                    packed_ordinals,
                    metadata,
                    activations: generate_activation_vector(
                        tensor.columns(),
                        artifact_id.activation_seed(),
                    ),
                },
            });
        }
    }
    Sqk1Artifact {
        artifact_id,
        model_revision: squarebit::MODEL_REVISION.to_owned(),
        model_sha256: hex_digest_bytes(),
        records,
    }
}

fn rewrite_digest(bytes: &mut Vec<u8>) {
    let digest = Sha256::digest(&bytes[..bytes.len() - 32]);
    bytes.truncate(bytes.len() - 32);
    bytes.extend_from_slice(digest.as_slice());
}

fn assert_close_vectors(expected: &[f32], actual: &[f32]) {
    assert_eq!(expected.len(), actual.len());
    for (&left, &right) in expected.iter().zip(actual) {
        assert!(
            (left - right).abs() <= 1.0e-3,
            "{left:.12e} != {right:.12e}"
        );
    }
}

fn fake_summary_u64(median: u64, mad: u64) -> DistributionSummaryU64 {
    DistributionSummaryU64 {
        sample_count: 30,
        median,
        p5: median,
        p95: median,
        minimum: median,
        mad,
    }
}

fn fake_summary_f64(median: f64, mad: f64) -> DistributionSummaryF64 {
    DistributionSummaryF64 {
        sample_count: 30,
        median,
        p5: median,
        p95: median,
        minimum: median,
        mad,
    }
}

fn fake_measurement(
    kernel: KernelId,
    representation: Sqk1RepresentationTag,
    total_median: u64,
    total_mad: u64,
    vectors_per_second: f64,
    vectors_mad: f64,
    preparation_median: u64,
    resident_input_bytes: usize,
    peak_temporary_bytes: usize,
) -> KernelMeasurement {
    let tensor = Sqk1TensorTag::SelfAttnQProj;
    let weight_count = tensor.rows() * tensor.columns();
    KernelMeasurement {
        descriptor: KernelCaseDescriptor {
            artifact_id: Sqk1ArtifactId::new(Sqk1Lane::Actual, 32).expect("artifact id"),
            tensor,
            representation,
            kernel,
        },
        timing_mode: KernelTimingMode::OneShot,
        cache_lane: KernelCacheLane::WarmCache,
        sample_count: 30,
        iterations_per_sample: 8,
        resident_input_bytes,
        peak_temporary_bytes,
        output_bytes: 576 * std::mem::size_of::<f32>(),
        warmup_output_digest: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            .to_owned(),
        retained_output_digest: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
            .to_owned(),
        preparation_ns: fake_summary_u64(preparation_median, 0),
        execution_ns: fake_summary_u64(total_median.saturating_sub(preparation_median), total_mad),
        total_latency_ns: fake_summary_u64(total_median, total_mad),
        vectors_per_second: fake_summary_f64(vectors_per_second, vectors_mad),
        source_weights_per_second: fake_summary_f64(
            vectors_per_second * weight_count as f64,
            vectors_mad * weight_count as f64,
        ),
        effective_bytes_per_second: fake_summary_f64(
            vectors_per_second * resident_input_bytes as f64,
            vectors_mad * resident_input_bytes as f64,
        ),
        correctness_tolerance_abs: 1.0e-3,
        correctness_tolerance_rel: 1.0e-3,
        alias_of: kernel.alias_of(),
        backend: KernelSimdBackend::SafeVectorized {
            runtime_label: "V3".to_owned(),
        },
        materialization_break_even_calls: None,
    }
}

fn fake_host(release_profile: bool, vectorized: bool) -> HostEnvironment {
    HostEnvironment {
        target_triple: "x86_64-pc-windows-msvc".to_owned(),
        target_arch: "x86_64".to_owned(),
        target_os: "windows".to_owned(),
        target_env: "msvc".to_owned(),
        rustc_version: "rustc test".to_owned(),
        processor_identifier: "test cpu".to_owned(),
        available_parallelism: 1,
        logical_processor_count: 1,
        detected_feature_labels: vec!["avx2".to_owned(), "fma".to_owned()],
        runtime_backend: if vectorized {
            KernelSimdBackend::SafeVectorized {
                runtime_label: "V3".to_owned(),
            }
        } else {
            KernelSimdBackend::Scalar
        },
        power_policy: "High performance".to_owned(),
        release_profile,
        thread_affinity_pinned: true,
        pinned_logical_core: Some(0),
    }
}

fn fake_report_measurements() -> Vec<KernelMeasurement> {
    let add_lut = fake_measurement(
        KernelId::AddLut,
        Sqk1RepresentationTag::AdditiveFourLevel,
        15_000_000,
        2,
        1.0e9 / 15_000_000.0,
        50.0,
        2_000_000,
        128,
        256,
    );
    let u4_lut = fake_measurement(
        KernelId::U4Lut,
        Sqk1RepresentationTag::UnrestrictedFourLevel,
        18_000_000,
        2,
        1.0e9 / 18_000_000.0,
        50.0,
        3_000_000,
        160,
        256,
    );
    let packed = fake_measurement(
        KernelId::PackedBitplaneAdd,
        Sqk1RepresentationTag::AdditiveFourLevel,
        16_000_000,
        2,
        1.0e9 / 16_000_000.0,
        50.0,
        1_500_000,
        192,
        512,
    );
    let mut axis = fake_measurement(
        KernelId::AxisAdd,
        Sqk1RepresentationTag::AdditiveFourLevel,
        16_000_000,
        2,
        1.0e9 / 16_000_000.0,
        50.0,
        1_500_000,
        192,
        512,
    );
    axis.warmup_output_digest
        .clone_from(&packed.warmup_output_digest);
    axis.retained_output_digest
        .clone_from(&packed.retained_output_digest);
    vec![add_lut, u4_lut, packed, axis]
}

fn fake_additive_findings(measurements: &[KernelMeasurement]) -> Vec<MatchedAdditiveFinding> {
    let add_lut = measurements
        .iter()
        .find(|measurement| measurement.descriptor.kernel == KernelId::AddLut)
        .expect("additive measurement");
    let u4_lut = measurements
        .iter()
        .find(|measurement| measurement.descriptor.kernel == KernelId::U4Lut)
        .expect("u4 measurement");
    let packed = measurements
        .iter()
        .find(|measurement| measurement.descriptor.kernel == KernelId::PackedBitplaneAdd)
        .expect("packed measurement");
    vec![
        MatchedAdditiveFinding {
            candidate: add_lut.descriptor.clone(),
            timing_mode: add_lut.timing_mode,
            cache_lane: add_lut.cache_lane,
            nondominated_against_controls: true,
            comparisons: vec![
                compare_kernel_measurements(add_lut, u4_lut).expect("additive vs u4"),
                compare_kernel_measurements(add_lut, packed).expect("additive vs packed"),
            ],
        },
        MatchedAdditiveFinding {
            candidate: packed.descriptor.clone(),
            timing_mode: packed.timing_mode,
            cache_lane: packed.cache_lane,
            nondominated_against_controls: true,
            comparisons: vec![compare_kernel_measurements(packed, u4_lut).expect("packed vs u4")],
        },
    ]
}

fn fake_axis_alias_checks(measurements: &[KernelMeasurement]) -> Vec<AxisAliasCheck> {
    let packed = measurements
        .iter()
        .find(|measurement| measurement.descriptor.kernel == KernelId::PackedBitplaneAdd)
        .expect("packed measurement");
    let axis = measurements
        .iter()
        .find(|measurement| measurement.descriptor.kernel == KernelId::AxisAdd)
        .expect("axis measurement");
    vec![AxisAliasCheck {
        packed_descriptor: packed.descriptor.clone(),
        axis_descriptor: axis.descriptor.clone(),
        timing_mode: axis.timing_mode,
        cache_lane: axis.cache_lane,
        shared_implementation: true,
        digests_match: true,
        resident_input_bytes_match: true,
        peak_temporary_bytes_match: true,
        latency_tie_within_noise: true,
        throughput_tie_within_noise: true,
    }]
}

fn fake_report() -> KernelBakeoffReport {
    let measurements = fake_report_measurements();
    let additive_findings = fake_additive_findings(&measurements);
    let axis_alias_checks = fake_axis_alias_checks(&measurements);
    KernelBakeoffReport {
        schema: squarebit::LLM_KERNEL_BAKEOFF_SCHEMA_VERSION,
        tool_version: "test",
        source_build_identity: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            .to_owned(),
        executable_sha256:
            "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".to_owned(),
        build_configuration: "compile_profile=release\ncfg_debug_assertions=false\nRUSTFLAGS=\nCARGO_ENCODED_RUSTFLAGS="
            .to_owned(),
        cargo_lock_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
            .to_owned(),
        mode: KernelBakeoffMode::AcceptedFullMatrix,
        acceptance: determine_report_acceptance(
            KernelBakeoffMode::AcceptedFullMatrix,
            &fake_host(true, true),
            &additive_findings,
            &axis_alias_checks,
            false,
        ),
        benchmark_identity: "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
            .to_owned(),
        randomized_order_seed: 1,
        benchmark_threads: 1,
        warmup_passes: 1,
        required_sample_ns: 100_000_000,
        cache_thrash_bytes: 64 * 1024 * 1024,
        host: fake_host(true, true),
        artifacts: Vec::new(),
        measurements,
        additive_findings,
        axis_alias_checks,
        second_process_ready: false,
        second_process_reference_identity: None,
    }
}

#[test]
fn sqk1_roundtrip_is_byte_exact() {
    let artifact = synthetic_canonical_artifact(
        Sqk1ArtifactId::new(Sqk1Lane::Actual, 32).expect("artifact id"),
    );
    let bytes = write_sqk1_artifact(&artifact).expect("serialize");
    let parsed =
        parse_sqk1_artifact(&bytes, Sqk1TargetValidation::IgnoreHostFeatures).expect("parse");
    let rewritten = write_sqk1_artifact(&parsed).expect("rewrite");

    assert_eq!(parsed, artifact);
    assert_eq!(rewritten, bytes);
}

#[test]
fn activation_generator_matches_frozen_seed_one_values() {
    let activations = generate_activation_vector(6, 1);
    let expected_bits = [
        0xbee0_6cc8,
        0x3eaf_3e98,
        0x3ee7_4434,
        0xbec9_2fa0,
        0xbf63_3cce,
        0x3f10_ce96,
    ];

    assert_eq!(
        activations
            .iter()
            .map(|value| value.to_bits())
            .collect::<Vec<_>>(),
        expected_bits
    );
}

#[test]
fn two_bit_packing_uses_the_frozen_bit_order() {
    let ordinals = [0_u8, 1, 2, 3, 3, 2, 1, 0];
    let packed = pack_two_bit_ordinals(&ordinals).expect("pack");
    let unpacked = squarebit::unpack_two_bit_ordinals(&packed, ordinals.len()).expect("unpack");

    assert_eq!(packed, vec![0b1110_0100, 0b0001_1011]);
    assert_eq!(unpacked, ordinals);
}

#[test]
fn parser_rejects_reserved_digest_trailing_and_provenance_failures() {
    let artifact = synthetic_canonical_artifact(
        Sqk1ArtifactId::new(Sqk1Lane::Balanced, 64).expect("artifact id"),
    );
    let bytes = write_sqk1_artifact(&artifact).expect("serialize");

    let mut reserved = bytes.clone();
    reserved[9] = 1;
    assert_eq!(
        parse_sqk1_artifact(&reserved, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::NonZeroReservedBytes {
            context: "file header"
        })
    );

    let mut digest = bytes.clone();
    let last = digest.len() - 1;
    digest[last] ^= 1;
    assert!(matches!(
        parse_sqk1_artifact(&digest, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::Sqk1DigestMismatch { .. })
    ));

    let mut trailing = bytes.clone();
    trailing.push(0);
    assert_eq!(
        parse_sqk1_artifact(&trailing, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::Sqk1TrailingBytes(1))
    );

    let mut provenance = bytes.clone();
    provenance[20] = b'x';
    rewrite_digest(&mut provenance);
    assert!(matches!(
        parse_sqk1_artifact(&provenance, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::InvalidSqk1ModelRevision(_))
    ));

    let mut wrong_count = bytes.clone();
    wrong_count[16..20].copy_from_slice(&8_u32.to_le_bytes());
    rewrite_digest(&mut wrong_count);
    assert_eq!(
        parse_sqk1_artifact(&wrong_count, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::InvalidSqk1RecordCount(8))
    );

    let mut balanced = bytes.clone();
    let record_header = squarebit::SQK1_FILE_HEADER_BYTES + squarebit::SQK1_RECORD_HEADER_BYTES;
    balanced[record_header] ^= 0b01;
    rewrite_digest(&mut balanced);
    assert!(matches!(
        parse_sqk1_artifact(&balanced, Sqk1TargetValidation::IgnoreHostFeatures),
        Err(LlmKernelBakeoffError::Sqk1BalancedOrdinalMismatch { .. })
    ));
}

#[test]
fn kernels_match_the_reference_owner_and_alias_controls() {
    let uniform = synthetic_case(Sqk1RepresentationTag::UniformInt2, 4, 64, 32);
    let unrestricted = synthetic_case(Sqk1RepresentationTag::UnrestrictedFourLevel, 4, 64, 32);
    let additive = synthetic_case(Sqk1RepresentationTag::AdditiveFourLevel, 4, 64, 32);

    let uniform_reference = reference_owner_output(&uniform).expect("uniform reference");
    let unrestricted_reference =
        reference_owner_output(&unrestricted).expect("unrestricted reference");
    let additive_reference = reference_owner_output(&additive).expect("additive reference");

    let uniform_kernels = [
        KernelId::F32Owner,
        KernelId::Int2Lut,
        KernelId::MaterializeThenF32,
    ];
    for kernel in uniform_kernels {
        let execution =
            execute_kernel_once(&uniform, kernel, KernelTimingMode::OneShot).expect("execute");
        assert_close_vectors(&uniform_reference, &execution.output);
    }

    let unrestricted_kernels = [KernelId::F32Owner, KernelId::U4Lut, KernelId::Interaction];
    for kernel in unrestricted_kernels {
        let mode = if kernel == KernelId::Interaction {
            KernelTimingMode::SteadyState
        } else {
            KernelTimingMode::OneShot
        };
        let execution = execute_kernel_once(&unrestricted, kernel, mode).expect("execute");
        assert_close_vectors(&unrestricted_reference, &execution.output);
    }

    let additive_kernels = [
        KernelId::F32Owner,
        KernelId::AddLut,
        KernelId::PackedBitplaneAdd,
        KernelId::AxisAdd,
        KernelId::Interaction,
        KernelId::MaterializeThenF32,
    ];
    for kernel in additive_kernels {
        let mode = if matches!(
            kernel,
            KernelId::PackedBitplaneAdd
                | KernelId::AxisAdd
                | KernelId::Interaction
                | KernelId::MaterializeThenF32
        ) {
            KernelTimingMode::SteadyState
        } else {
            KernelTimingMode::OneShot
        };
        let execution = execute_kernel_once(&additive, kernel, mode).expect("execute");
        assert_close_vectors(&additive_reference, &execution.output);
    }
}

#[test]
fn axis_additive_alias_reuses_the_bitplane_kernel_bytes_and_digest() {
    let additive = synthetic_case(Sqk1RepresentationTag::AdditiveFourLevel, 4, 64, 32);
    let packed = execute_kernel_once(
        &additive,
        KernelId::PackedBitplaneAdd,
        KernelTimingMode::SteadyState,
    )
    .expect("packed execution");
    let axis = execute_kernel_once(&additive, KernelId::AxisAdd, KernelTimingMode::SteadyState)
        .expect("axis execution");

    assert_eq!(axis.alias_of, Some(KernelId::PackedBitplaneAdd));
    assert_eq!(axis.output_digest, packed.output_digest);
    assert_eq!(axis.resident_input_bytes, packed.resident_input_bytes);
    assert_eq!(axis.peak_temporary_bytes, packed.peak_temporary_bytes);
}

#[test]
fn malformed_kernel_cases_fail_closed() {
    let mut bad_length = synthetic_case(Sqk1RepresentationTag::UniformInt2, 2, 32, 32);
    bad_length.packed_ordinals.pop();
    assert!(matches!(
        reference_owner_output(&bad_length),
        Err(LlmKernelBakeoffError::InvalidKernelCase(_))
    ));

    let mut bad_metadata = synthetic_case(Sqk1RepresentationTag::AdditiveFourLevel, 2, 32, 32);
    bad_metadata.metadata[1] = f32::NAN;
    assert!(matches!(
        execute_kernel_once(&bad_metadata, KernelId::AddLut, KernelTimingMode::OneShot),
        Err(LlmKernelBakeoffError::NonFiniteMetadata { .. })
    ));

    assert!(matches!(
        pack_two_bit_ordinals(&[4]),
        Err(LlmKernelBakeoffError::Sqk1InvalidOrdinal { .. })
    ));
}

#[test]
fn noise_dominance_and_report_acceptance_follow_the_spec() {
    let candidate = fake_measurement(
        KernelId::AddLut,
        Sqk1RepresentationTag::AdditiveFourLevel,
        100,
        2,
        10_000.0,
        50.0,
        20,
        128,
        0,
    );
    let control = fake_measurement(
        KernelId::U4Lut,
        Sqk1RepresentationTag::UnrestrictedFourLevel,
        120,
        2,
        8_000.0,
        50.0,
        25,
        160,
        16,
    );
    let comparison = compare_kernel_measurements(&candidate, &control).expect("compare");
    assert!(comparison.candidate_dominates_control);
    assert!(!comparison.control_dominates_candidate);
    let noise = kernel_noise_fraction(&candidate.total_latency_ns, &control.total_latency_ns)
        .expect("noise");
    assert!((noise - 0.036_666_666_666_666_67).abs() < 1.0e-15);
    assert!(
        kernel_measurement_dominates(&candidate, &control).expect("dominance"),
        "candidate should dominate the slower, larger control"
    );

    let finding = MatchedAdditiveFinding {
        candidate: candidate.descriptor.clone(),
        timing_mode: KernelTimingMode::OneShot,
        cache_lane: KernelCacheLane::WarmCache,
        nondominated_against_controls: true,
        comparisons: vec![comparison],
    };
    let alias = AxisAliasCheck {
        packed_descriptor: KernelCaseDescriptor {
            artifact_id: Sqk1ArtifactId::new(Sqk1Lane::Actual, 32).expect("artifact id"),
            tensor: Sqk1TensorTag::SelfAttnQProj,
            representation: Sqk1RepresentationTag::AdditiveFourLevel,
            kernel: KernelId::PackedBitplaneAdd,
        },
        axis_descriptor: KernelCaseDescriptor {
            artifact_id: Sqk1ArtifactId::new(Sqk1Lane::Actual, 32).expect("artifact id"),
            tensor: Sqk1TensorTag::SelfAttnQProj,
            representation: Sqk1RepresentationTag::AdditiveFourLevel,
            kernel: KernelId::AxisAdd,
        },
        timing_mode: KernelTimingMode::OneShot,
        cache_lane: KernelCacheLane::WarmCache,
        shared_implementation: true,
        digests_match: true,
        resident_input_bytes_match: true,
        peak_temporary_bytes_match: true,
        latency_tie_within_noise: true,
        throughput_tie_within_noise: true,
    };

    assert!(matches!(
        determine_report_acceptance(
            KernelBakeoffMode::QuickDiagnostic,
            &fake_host(true, true),
            std::slice::from_ref(&finding),
            std::slice::from_ref(&alias),
            true
        ),
        KernelBakeoffAcceptance::Held { .. }
    ));
    assert!(matches!(
        determine_report_acceptance(
            KernelBakeoffMode::AcceptedFullMatrix,
            &fake_host(true, false),
            std::slice::from_ref(&finding),
            std::slice::from_ref(&alias),
            true
        ),
        KernelBakeoffAcceptance::Held { .. }
    ));
    assert!(matches!(
        determine_report_acceptance(
            KernelBakeoffMode::AcceptedFullMatrix,
            &fake_host(true, true),
            std::slice::from_ref(&finding),
            std::slice::from_ref(&alias),
            false
        ),
        KernelBakeoffAcceptance::Held { .. }
    ));
    assert_eq!(
        determine_report_acceptance(
            KernelBakeoffMode::AcceptedFullMatrix,
            &fake_host(true, true),
            &[finding],
            &[alias],
            true
        ),
        KernelBakeoffAcceptance::Accepted
    );
}

#[test]
fn zero_preparation_cost_is_exact_and_compare_propagates_errors() {
    let candidate = fake_measurement(
        KernelId::PackedBitplaneAdd,
        Sqk1RepresentationTag::AdditiveFourLevel,
        80,
        1,
        12_000.0,
        10.0,
        0,
        64,
        0,
    );
    let control = fake_measurement(
        KernelId::AddLut,
        Sqk1RepresentationTag::AdditiveFourLevel,
        100,
        1,
        10_000.0,
        10.0,
        12,
        96,
        0,
    );

    assert!(
        kernel_measurement_dominates(&candidate, &control).expect("dominance"),
        "zero steady-state preparation should behave as an exact zero-cost metric"
    );
    assert!(
        compare_kernel_measurements(&candidate, &control)
            .expect("comparison")
            .candidate_dominates_control
    );

    let mut invalid = control.clone();
    invalid.total_latency_ns.median = 0;
    assert!(matches!(
        compare_kernel_measurements(&candidate, &invalid),
        Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
            if reason.contains("zero or nonfinite medians")
    ));
}

#[test]
fn execution_byte_accounting_matches_timing_mode_equations_for_every_kernel() {
    let decode_scratch = std::mem::size_of::<[f32; 64]>();
    let cases = [
        synthetic_case(Sqk1RepresentationTag::UniformInt2, 4, 64, 32),
        synthetic_case(Sqk1RepresentationTag::UnrestrictedFourLevel, 4, 64, 32),
        synthetic_case(Sqk1RepresentationTag::AdditiveFourLevel, 4, 64, 32),
    ];
    for case in &cases {
        let canonical = case.canonical_input_bytes();
        let activations = case.activation_bytes();
        let metadata = case.metadata_bytes();
        let dense = case.dense_weight_bytes().expect("dense bytes");
        let bitplanes = case.bitplane_state_bytes().expect("bitplane bytes");
        let dense_steady_resident = activations + dense;
        let bitplane_steady_resident = activations + metadata + bitplanes;

        let expectations = match case.representation {
            Sqk1RepresentationTag::UniformInt2 => vec![
                (
                    KernelId::F32Owner,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
                (
                    KernelId::Int2Lut,
                    canonical,
                    decode_scratch,
                    canonical,
                    decode_scratch,
                ),
                (
                    KernelId::MaterializeThenF32,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
            ],
            Sqk1RepresentationTag::UnrestrictedFourLevel => vec![
                (
                    KernelId::F32Owner,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
                (
                    KernelId::U4Lut,
                    canonical,
                    decode_scratch,
                    canonical,
                    decode_scratch,
                ),
                (
                    KernelId::Interaction,
                    canonical,
                    bitplanes + decode_scratch * 3,
                    bitplane_steady_resident,
                    decode_scratch * 3,
                ),
                (
                    KernelId::MaterializeThenF32,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
            ],
            Sqk1RepresentationTag::AdditiveFourLevel => vec![
                (
                    KernelId::F32Owner,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
                (
                    KernelId::AddLut,
                    canonical,
                    decode_scratch,
                    canonical,
                    decode_scratch,
                ),
                (
                    KernelId::PackedBitplaneAdd,
                    canonical,
                    bitplanes + decode_scratch * 2,
                    bitplane_steady_resident,
                    decode_scratch * 2,
                ),
                (
                    KernelId::AxisAdd,
                    canonical,
                    bitplanes + decode_scratch * 2,
                    bitplane_steady_resident,
                    decode_scratch * 2,
                ),
                (
                    KernelId::Interaction,
                    canonical,
                    bitplanes + decode_scratch * 3,
                    bitplane_steady_resident,
                    decode_scratch * 3,
                ),
                (
                    KernelId::MaterializeThenF32,
                    canonical,
                    dense,
                    dense_steady_resident,
                    0,
                ),
            ],
        };

        for (
            kernel,
            expected_one_shot_resident,
            expected_one_shot_temporary,
            expected_steady_resident,
            expected_steady_temporary,
        ) in expectations
        {
            let one_shot = execute_kernel_once(case, kernel, KernelTimingMode::OneShot)
                .unwrap_or_else(|error| {
                    panic!(
                        "{} {} one-shot execution failed: {error}",
                        case.representation.label(),
                        kernel.label()
                    )
                });
            assert_eq!(
                one_shot.resident_input_bytes,
                expected_one_shot_resident,
                "{} {} one-shot resident bytes",
                case.representation.label(),
                kernel.label()
            );
            assert_eq!(
                one_shot.peak_temporary_bytes,
                expected_one_shot_temporary,
                "{} {} one-shot temporary bytes",
                case.representation.label(),
                kernel.label()
            );

            let steady = execute_kernel_once(case, kernel, KernelTimingMode::SteadyState)
                .unwrap_or_else(|error| {
                    panic!(
                        "{} {} steady-state execution failed: {error}",
                        case.representation.label(),
                        kernel.label()
                    )
                });
            assert_eq!(
                steady.resident_input_bytes,
                expected_steady_resident,
                "{} {} steady-state resident bytes",
                case.representation.label(),
                kernel.label()
            );
            assert_eq!(
                steady.peak_temporary_bytes,
                expected_steady_temporary,
                "{} {} steady-state temporary bytes",
                case.representation.label(),
                kernel.label()
            );
        }
    }
}

#[test]
fn second_process_reproduction_holds_on_cargo_lock_mismatch() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let bad_lock = serialized.replace(
        "cargo_lock_sha256=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "cargo_lock_sha256=cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
    );

    report
        .apply_second_process_reproduction(&bad_lock)
        .expect("apply reproduction");
    assert!(!report.second_process_ready);
    assert!(matches!(
        &report.acceptance,
        KernelBakeoffAcceptance::Held { reason }
            if reason.contains("Cargo.lock SHA-256 mismatch")
    ));
}

#[test]
fn second_process_reproduction_rejects_mutated_axis_alias_gate() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let bad_axis = serialized.replace(
        "latency_tie_within_noise=true",
        "latency_tie_within_noise=false",
    );
    assert!(matches!(
        report.apply_second_process_reproduction(&bad_axis),
        Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
            if reason.contains("serialized axis alias")
    ));
}

#[test]
fn second_process_reproduction_rejects_mutated_measurement_summary_with_stale_flags() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let stale_flags =
        serialized.replacen("peak_temporary_bytes=256", "peak_temporary_bytes=1024", 1);
    assert!(matches!(
        report.apply_second_process_reproduction(&stale_flags),
        Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
            if reason.contains("serialized additive")
    ));
}

#[test]
fn second_process_reproduction_rejects_mutated_comparison_noise() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let comparison_line = serialized
        .lines()
        .find(|line| line.starts_with("comparison:"))
        .expect("comparison line");
    let (comparison_prefix, noise_and_suffix) = comparison_line
        .split_once("noise=")
        .expect("comparison noise");
    let (_, suffix) = noise_and_suffix.split_once(':').expect("noise suffix");
    let mutated_line = format!("{comparison_prefix}noise=2.000000000000e-02:{suffix}");
    let bad_noise = serialized.replacen(comparison_line, &mutated_line, 1);
    let result = report.apply_second_process_reproduction(&bad_noise);
    assert!(
        matches!(
            result,
            Err(LlmKernelBakeoffError::BenchmarkRejected(ref reason))
                if reason.contains("serialized additive comparison noise mismatch")
        ),
        "unexpected result: {result:?}"
    );
}

#[test]
fn second_process_reproduction_holds_on_executable_and_build_configuration_mismatches() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let bad_executable = serialized.replace(
        "executable_sha256=cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
        "executable_sha256=dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
    );

    report
        .apply_second_process_reproduction(&bad_executable)
        .expect("apply reproduction");
    assert!(matches!(
        &report.acceptance,
        KernelBakeoffAcceptance::Held { reason }
            if reason.contains("executable SHA-256 mismatch")
    ));

    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let bad_build_configuration =
        serialized.replace("compile_profile=release", "compile_profile=debug");
    report
        .apply_second_process_reproduction(&bad_build_configuration)
        .expect("apply reproduction");
    assert!(matches!(
        &report.acceptance,
        KernelBakeoffAcceptance::Held { reason }
            if reason.contains("build configuration mismatch")
    ));
}

#[test]
fn second_process_reproduction_promotes_matching_full_reports() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");

    report
        .apply_second_process_reproduction(&serialized)
        .expect("apply reproduction");

    assert!(report.second_process_ready);
    assert_eq!(
        report.second_process_reference_identity.as_deref(),
        Some("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef")
    );
    assert_eq!(report.acceptance, KernelBakeoffAcceptance::Accepted);
    report.assert_accepted().expect("accepted report");
}

#[test]
fn second_process_reproduction_holds_on_identity_mismatch() {
    let mut report = fake_report();
    let reference = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&reference).expect("serialize");
    let mismatched = serialized.replace(
        "benchmark_identity=0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        "benchmark_identity=ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
    );

    report
        .apply_second_process_reproduction(&mismatched)
        .expect("apply reproduction");

    assert!(!report.second_process_ready);
    assert!(matches!(
        &report.acceptance,
        KernelBakeoffAcceptance::Held { reason }
            if reason.contains("benchmark identity mismatch")
    ));
}

#[test]
fn second_process_reproduction_allows_valid_iteration_count_differences() {
    let mut report = fake_report();
    let serialized = serialize_llm_kernel_bakeoff_report(&report).expect("serialize");
    let varied_iterations =
        serialized.replace("iterations_per_sample=8", "iterations_per_sample=9");

    report
        .apply_second_process_reproduction(&varied_iterations)
        .expect("apply reproduction");

    assert!(report.second_process_ready);
    assert_eq!(report.acceptance, KernelBakeoffAcceptance::Accepted);
}

#[test]
fn second_process_reproduction_rejects_zero_or_inadequate_iteration_counts() {
    let mut zero_iterations_report = fake_report();
    let serialized =
        serialize_llm_kernel_bakeoff_report(&zero_iterations_report).expect("serialize");
    let zero_iterations = serialized.replace("iterations_per_sample=8", "iterations_per_sample=0");
    assert!(matches!(
        zero_iterations_report.apply_second_process_reproduction(&zero_iterations),
        Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
            if reason.contains("iterations per sample must be positive")
    ));

    let mut inadequate_iterations_report = fake_report();
    let inadequate_iterations =
        serialized.replace("iterations_per_sample=8", "iterations_per_sample=1");
    assert!(matches!(
        inadequate_iterations_report.apply_second_process_reproduction(&inadequate_iterations),
        Err(LlmKernelBakeoffError::BenchmarkRejected(reason))
            if reason.contains("median normalized sample elapsed")
    ));
}
