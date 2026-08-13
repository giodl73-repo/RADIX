use squarebit::{
    build_token_blocks, compute_group_decisions, evaluate_paired_position_metrics,
    evaluation_artifact_manifest, fit_optimal_additive_levels, join_corpus_rows,
    load_text_rows_from_parquet_bytes, projection_tensor_specs, quantize_optimal_additive_group,
    quantize_uniform_affine_group, quantize_unrestricted_four_level_group,
    serialized_bit_accounting, tokenize_joined_text, verify_artifact_bytes, AdditiveEligibility,
    ArtifactSpec, BlockMetrics, EvaluationCorpusManifest, ExactModelComparison, FrozenLlamaConfig,
    GroupDecision, LlmWholeModelQualityError, ModelMetrics, ModelVariantId, ModelVariantKind,
    ReportAcceptance, VariantReport, WholeModelEvaluationMode, WholeModelQualityReport,
};
use tokenizers::Tokenizer;

fn assert_close(left: f64, right: f64) {
    assert!(
        (left - right).abs() < 1.0e-10,
        "{left:.12e} != {right:.12e}"
    );
}

fn pinned_config() -> FrozenLlamaConfig {
    FrozenLlamaConfig {
        hidden_size: 576,
        intermediate_size: 1_536,
        vocab_size: 49_152,
        num_hidden_layers: 30,
        num_attention_heads: 9,
        num_key_value_heads: 3,
        rms_norm_eps: 1.0e-5,
        rope_theta: 100_000.0,
        max_position_embeddings: 8_192,
        tie_word_embeddings: true,
        model_type: "llama".to_owned(),
        torch_dtype: "bfloat16".to_owned(),
    }
}

fn metrics(mean_nll: f64, mean_js: f64, agreement_count: u64, token_count: u64) -> ModelMetrics {
    let token_count_f64 = f64::from(u32::try_from(token_count).unwrap());
    let agreement_count_f64 = f64::from(u32::try_from(agreement_count).unwrap());
    ModelMetrics {
        summed_nll: mean_nll * token_count_f64,
        token_count,
        mean_nll,
        perplexity: mean_nll.exp(),
        mean_js_divergence: mean_js,
        max_js_divergence: mean_js,
        top_token_agreement_count: agreement_count,
        top_token_agreement_fraction: agreement_count_f64 / token_count_f64,
        per_block: vec![BlockMetrics {
            block_index: 0,
            summed_nll: mean_nll * token_count_f64,
            top_token_agreement_count: agreement_count,
            scored_token_count: token_count,
        }],
    }
}

fn variant_report(
    kind: ModelVariantKind,
    group_size: usize,
    mean_nll: f64,
    mean_js: f64,
    agreement_count: u64,
    total_bits: u64,
) -> VariantReport {
    let token_count = 10;
    VariantReport {
        id: ModelVariantId::quantized(kind, group_size).unwrap_or(ModelVariantId {
            kind,
            group_size: Some(group_size),
        }),
        quantized_tensor_count: 210,
        quantized_weight_count: 100,
        group_count: 10,
        reconstruction_sse: 1.0,
        bits: squarebit::SerializedBitAccounting {
            index_bits: 1,
            metadata_bits: 2,
            retained_bf16_bits: total_bits.saturating_sub(3),
            total_bits,
        },
        metrics: metrics(mean_nll, mean_js, agreement_count, token_count),
        absolute_perplexity_change: 0.0,
        relative_perplexity_change: 0.0,
    }
}

#[test]
fn artifact_verification_accepts_exact_bytes_and_rejects_drift() {
    let spec = ArtifactSpec {
        relative_path: "fixture.bin",
        expected_bytes: 3,
        expected_sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    };

    let verified = verify_artifact_bytes(spec, b"abc").unwrap();
    assert_eq!(verified.relative_path, "fixture.bin");
    assert_eq!(
        verify_artifact_bytes(spec, b"ab"),
        Err(LlmWholeModelQualityError::ArtifactLengthMismatch {
            path: "fixture.bin".to_owned(),
            expected: 3,
            actual: 2,
        })
    );
    match verify_artifact_bytes(spec, b"abd") {
        Err(LlmWholeModelQualityError::ArtifactDigestMismatch { path, .. }) => {
            assert_eq!(path, "fixture.bin");
        }
        other => panic!("unexpected digest result: {other:?}"),
    }
}

#[test]
fn corpus_joining_and_blocking_preserve_frozen_rules() {
    assert_eq!(
        join_corpus_rows(&["alpha".to_owned(), String::new(), "beta".to_owned()]),
        "alpha\n\n\n\nbeta"
    );
    let manifest = build_token_blocks(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 4).unwrap();

    assert_eq!(manifest.complete_blocks.len(), 2);
    assert_eq!(manifest.complete_blocks[0].tokens, vec![0, 1, 2, 3]);
    assert_eq!(manifest.complete_blocks[1].tokens, vec![4, 5, 6, 7]);
    assert_eq!(manifest.dropped_tail_token_count, 2);
    assert_eq!(manifest.scored_token_count().unwrap(), 6);
}

#[test]
fn frozen_projection_manifest_covers_all_210_matrices() {
    let specs = projection_tensor_specs(&pinned_config()).unwrap();

    assert_eq!(specs.len(), 210);
    assert_eq!(specs[0].name, "model.layers.0.self_attn.q_proj.weight");
    assert_eq!((specs[0].rows, specs[0].columns), (576, 576));
    assert_eq!((specs[1].rows, specs[1].columns), (192, 576));
    assert_eq!(
        specs
            .last()
            .map(|spec| (spec.name.as_str(), spec.rows, spec.columns)),
        Some(("model.layers.29.mlp.down_proj.weight", 576, 1_536))
    );
}

#[test]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::float_cmp
)]
fn quantizers_follow_the_specified_controls() {
    let uniform = quantize_uniform_affine_group(&[0.0, 1.5, 3.0], 4).unwrap();
    assert_eq!(uniform.ordinals, vec![0, 1, 3]);
    assert_eq!(uniform.reconstructed, vec![0.0, 1.0, 3.0]);

    let unrestricted =
        quantize_unrestricted_four_level_group(&[-4.0, -4.0, -1.0, -1.0, 1.0, 1.0, 4.0, 4.0])
            .unwrap();
    assert_eq!(
        unrestricted.reconstructed,
        vec![-4.0, -4.0, -1.0, -1.0, 1.0, 1.0, 4.0, 4.0]
    );

    let additive =
        quantize_optimal_additive_group(&[-6.0, -4.0, -1.0, 0.0, 2.0, 3.0, 7.0, 9.0]).unwrap();
    assert!(additive.unrestricted_sse <= additive.squared_error + 1.0e-10);
    assert!(additive.squared_error <= additive.projected_sse + 1.0e-10);

    let mut state = 1_u64;
    let rounding_fixture = (0..32)
        .map(|_| {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((state >> 32) as i32) as f32 * 1.0e-6
        })
        .collect::<Vec<_>>();
    let rounded = quantize_optimal_additive_group(&rounding_fixture).unwrap();
    let ideal = fit_optimal_additive_levels(
        &rounding_fixture
            .iter()
            .copied()
            .map(f64::from)
            .collect::<Vec<_>>(),
    )
    .unwrap();
    assert_ne!(rounded.levels, ideal.levels.map(|level| level as f32));
    assert_eq!(
        rounded.levels,
        [
            rounded.midpoint - rounded.outer_offset,
            rounded.midpoint - rounded.inner_offset,
            rounded.midpoint + rounded.inner_offset,
            rounded.midpoint + rounded.outer_offset,
        ]
    );
    for (&ordinal, &reconstructed) in rounded.ordinals.iter().zip(&rounded.reconstructed) {
        assert_eq!(reconstructed, rounded.levels[usize::from(ordinal)]);
    }
}

#[test]
fn paired_metrics_and_bit_accounting_match_manual_fixtures() {
    let paired = evaluate_paired_position_metrics(&[0.0, 0.0], &[0.0, 1.0], 1).unwrap();
    let expected_candidate_nll = (1.0_f64.exp() + 1.0).ln() - 1.0;

    assert_close(paired.baseline_nll, std::f64::consts::LN_2);
    assert_close(paired.candidate_nll, expected_candidate_nll);
    assert!(paired.js_divergence > 0.0);
    assert!(paired.top_token_match);

    let bits = serialized_bit_accounting(
        ModelVariantId::quantized(ModelVariantKind::OptimalAdditiveFourLevel, 32).unwrap(),
        100,
        5,
        20,
    )
    .unwrap();
    assert_eq!(bits.index_bits, 200);
    assert_eq!(bits.metadata_bits, 480);
    assert_eq!(bits.retained_bf16_bits, 320);
    assert_eq!(bits.total_bits, 1_000);
}

#[allow(clippy::too_many_lines)]
#[test]
fn decision_rule_and_report_acceptance_follow_the_spec() {
    let variants = vec![
        variant_report(ModelVariantKind::UniformInt2, 32, 1.1, 0.2, 8, 120),
        variant_report(
            ModelVariantKind::UnrestrictedFourLevel,
            32,
            1.0,
            0.1,
            9,
            130,
        ),
        variant_report(
            ModelVariantKind::OptimalAdditiveFourLevel,
            32,
            1.0,
            0.1,
            9,
            100,
        ),
        variant_report(ModelVariantKind::UniformInt2, 64, 1.0, 0.1, 10, 80),
        variant_report(
            ModelVariantKind::UnrestrictedFourLevel,
            64,
            0.9,
            0.09,
            10,
            90,
        ),
        variant_report(
            ModelVariantKind::OptimalAdditiveFourLevel,
            64,
            1.2,
            0.2,
            8,
            80,
        ),
        variant_report(ModelVariantKind::UniformInt4, 64, 0.8, 0.05, 10, 160),
    ];
    let decisions = compute_group_decisions(&variants).unwrap();

    assert_eq!(decisions.len(), 2);
    assert_eq!(
        decisions,
        vec![
            GroupDecision {
                group_size: 32,
                additive_dominated: false,
                nondominated_variants: vec![ModelVariantKind::OptimalAdditiveFourLevel],
                dominance_pairs: vec![
                    squarebit::DominancePair {
                        dominator: ModelVariantKind::OptimalAdditiveFourLevel,
                        dominated: ModelVariantKind::UniformInt2,
                    },
                    squarebit::DominancePair {
                        dominator: ModelVariantKind::OptimalAdditiveFourLevel,
                        dominated: ModelVariantKind::UnrestrictedFourLevel,
                    },
                ],
            },
            GroupDecision {
                group_size: 64,
                additive_dominated: true,
                nondominated_variants: vec![
                    ModelVariantKind::UniformInt2,
                    ModelVariantKind::UnrestrictedFourLevel
                ],
                dominance_pairs: vec![squarebit::DominancePair {
                    dominator: ModelVariantKind::UniformInt2,
                    dominated: ModelVariantKind::OptimalAdditiveFourLevel,
                }],
            },
        ]
    );

    let report = WholeModelQualityReport {
        schema: squarebit::WHOLE_MODEL_QUALITY_SCHEMA_VERSION,
        tool_version: "test",
        mode: WholeModelEvaluationMode::AcceptedFullCorpus,
        acceptance: ReportAcceptance::Accepted,
        artifacts: evaluation_artifact_manifest()
            .into_iter()
            .map(|artifact| squarebit::VerifiedArtifact {
                relative_path: artifact.relative_path.to_owned(),
                bytes: artifact.expected_bytes,
                sha256: artifact.expected_sha256.to_owned(),
            })
            .collect(),
        corpus: EvaluationCorpusManifest {
            joined_row_count: 4_358,
            joined_text_bytes: 100,
            total_token_count: 2_048,
            full_complete_block_count: 1,
            evaluated_complete_block_count: 1,
            block_token_count: 2_048,
            dropped_tail_token_count: 0,
        },
        owner_metrics: metrics(1.0, 0.0, 10, 10),
        owner_repeat: ExactModelComparison {
            token_count: 10,
            left_mean_nll: 1.0,
            right_mean_nll: 1.0 + 1.0e-8,
            max_logit_abs_difference: 1.0e-6,
            argmax_match_count: 10,
        },
        adapter_match: ExactModelComparison {
            token_count: 10,
            left_mean_nll: 1.0,
            right_mean_nll: 1.0 + 1.0e-8,
            max_logit_abs_difference: 1.0e-6,
            argmax_match_count: 10,
        },
        variants: variants.clone(),
        group_decisions: decisions.clone(),
        additive_eligibility: AdditiveEligibility::EligibleForKernelBakeoff,
    };
    report.assert_accepted().unwrap();

    let held = WholeModelQualityReport {
        mode: WholeModelEvaluationMode::DiagnosticBoundedBlocks {
            max_complete_blocks: 1,
        },
        acceptance: ReportAcceptance::Held {
            reason: "diagnostic".to_owned(),
        },
        ..report
    };
    assert!(held.assert_accepted().is_err());
}

#[test]
fn malformed_inputs_fail_closed() {
    assert!(FrozenLlamaConfig::from_json_bytes(b"{").is_err());
    assert!(load_text_rows_from_parquet_bytes(b"not parquet").is_err());

    let tokenizer = Tokenizer::from_bytes(
        br#"{
            "version":"1.0",
            "truncation":null,
            "padding":null,
            "added_tokens":[],
            "normalizer":null,
            "pre_tokenizer":null,
            "post_processor":null,
            "decoder":null,
            "model":{"type":"WordLevel","vocab":{"abc":7,"<unk>":0},"unk_token":"<unk>"}
        }"#,
    )
    .unwrap();
    assert_eq!(
        tokenize_joined_text(&tokenizer, "abc", 4),
        Err(LlmWholeModelQualityError::TokenIdOutOfRange {
            token_id: 7,
            vocab_size: 4,
        })
    );
}
