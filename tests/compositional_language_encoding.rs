use squarebit::{
    compositional_corpus_record, compositional_split_record,
    run_compositional_language_encoding_bakeoff, CompositionalCorpusKind,
    CompositionalEncodingKind, CompositionalLanguageClassification,
    CompositionalLanguageEncodingAcceptance, CompositionalLanguageEncodingMode,
    CompositionalMeasurementKey, CompositionalSplitKind, EventMeaning, NavigationMeaning,
};
use std::path::Path;
use std::sync::OnceLock;

fn quick_report() -> &'static squarebit::CompositionalLanguageEncodingReport {
    static REPORT: OnceLock<squarebit::CompositionalLanguageEncodingReport> = OnceLock::new();
    REPORT.get_or_init(|| {
        run_compositional_language_encoding_bakeoff(
            Path::new(env!("CARGO_MANIFEST_DIR")),
            CompositionalLanguageEncodingMode::QuickDiagnostic,
        )
        .expect("quick compositional-language report")
    })
}

#[test]
fn corpus_counts_and_digests_are_frozen() {
    let navigation = compositional_corpus_record(CompositionalCorpusKind::Navigation)
        .expect("navigation record");
    assert_eq!(navigation.meaning_count, 64);
    assert_eq!(navigation.example_count, 64);
    assert_eq!(navigation.template_count, 1);
    assert_eq!(
        navigation.meaning_digest,
        "0c2f4c8e598b2c3fad809162267bc7cb5546181adb1600470d1c7414bb7dfa3d"
    );
    assert_eq!(
        navigation.surface_digest,
        "a28962be2ec74f81f27f71d1da64faaafe4c7fa21333d3dc8809e294cc12acbc"
    );

    let event = compositional_corpus_record(CompositionalCorpusKind::Event).expect("event record");
    assert_eq!(event.meaning_count, 128);
    assert_eq!(event.example_count, 256);
    assert_eq!(event.template_count, 2);
    assert_eq!(
        event.meaning_digest,
        "23072360299a705f3e5210cbc1985484031e8e6ba4595a72cc734ac615e72a9f"
    );
    assert_eq!(
        event.surface_digest,
        "294e0d62763e085e27b32546c12e806dbcdd3ab49f7041375397f6e48b776bc0"
    );
}

#[test]
fn splits_preserve_atom_coverage_and_unseen_combo_rules() {
    let navigation_iid = compositional_split_record(
        CompositionalCorpusKind::Navigation,
        CompositionalSplitKind::Iid,
    )
    .expect("navigation iid");
    assert_eq!(navigation_iid.train_meaning_count, 48);
    assert_eq!(navigation_iid.test_meaning_count, 16);
    assert!(navigation_iid.all_atoms_in_train);
    assert!(navigation_iid.pairwise_coverage_in_train);
    assert!(navigation_iid.holdout_meanings_unseen);
    assert!(navigation_iid.semantic_first_membership);

    let navigation_lexical = compositional_split_record(
        CompositionalCorpusKind::Navigation,
        CompositionalSplitKind::LexicalRecombination,
    )
    .expect("navigation lexical");
    assert_eq!(navigation_lexical.train_meaning_count, 60);
    assert_eq!(navigation_lexical.test_meaning_count, 4);
    assert!(navigation_lexical.all_atoms_in_train);
    assert!(navigation_lexical.holdout_meanings_unseen);

    let event_cross = compositional_split_record(
        CompositionalCorpusKind::Event,
        CompositionalSplitKind::CrossFeature,
    )
    .expect("event cross");
    assert_eq!(event_cross.train_meaning_count, 112);
    assert_eq!(event_cross.test_meaning_count, 16);
    assert!(event_cross.all_atoms_in_train);
    assert!(event_cross.pairwise_coverage_in_train);
    assert!(event_cross.holdout_meanings_unseen);

    let event_template = compositional_split_record(
        CompositionalCorpusKind::Event,
        CompositionalSplitKind::TemplateTransfer,
    )
    .expect("event template");
    assert_eq!(event_template.train_meaning_count, 128);
    assert_eq!(event_template.test_meaning_count, 128);
    assert!(!event_template.holdout_meanings_unseen);
}

#[test]
fn product_and_packed_semantics_roundtrip_exactly() {
    for ordinal in 0..64 {
        let meaning = NavigationMeaning::from_ordinal(ordinal).expect("navigation meaning");
        assert_eq!(
            NavigationMeaning::from_product_state(meaning.product_state().expect("product"))
                .expect("roundtrip"),
            meaning
        );
        assert_eq!(
            NavigationMeaning::from_packed_features(meaning.packed_features()).expect("packed"),
            meaning
        );
    }
    for ordinal in 0..128 {
        let meaning = EventMeaning::from_ordinal(ordinal).expect("event meaning");
        assert_eq!(
            EventMeaning::from_product_state(meaning.product_state().expect("product"))
                .expect("roundtrip"),
            meaning
        );
        assert_eq!(
            EventMeaning::from_packed_features(meaning.packed_features()).expect("packed"),
            meaning
        );
    }
}

#[test]
fn product_and_packed_alias_identity_is_exact() {
    let report = quick_report();
    for corpus in CompositionalCorpusKind::ALL {
        for split in match corpus {
            CompositionalCorpusKind::Navigation => vec![
                CompositionalSplitKind::Iid,
                CompositionalSplitKind::LexicalRecombination,
                CompositionalSplitKind::CrossFeature,
            ],
            CompositionalCorpusKind::Event => vec![
                CompositionalSplitKind::Iid,
                CompositionalSplitKind::LexicalRecombination,
                CompositionalSplitKind::CrossFeature,
                CompositionalSplitKind::TemplateTransfer,
            ],
        } {
            let product = report
                .find_measurement(CompositionalMeasurementKey {
                    corpus,
                    split,
                    encoding: CompositionalEncodingKind::ProductState,
                    dimension: None,
                })
                .expect("product measurement");
            let alias = report
                .find_alias(corpus, split, CompositionalEncodingKind::PackedFeatures)
                .expect("packed alias");
            assert_eq!(alias.target, CompositionalEncodingKind::ProductState);
            assert_eq!(alias.feature_digest, product.feature_digest);
            assert_eq!(alias.output_digest, product.output_digest);
        }
    }
}

#[test]
fn edit_locality_matches_the_frozen_navigation_pattern() {
    let report = quick_report();
    let product = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::ProductState,
            dimension: None,
        })
        .expect("product measurement");
    let factored = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::FactoredOneHot,
            dimension: None,
        })
        .expect("factored one-hot measurement");
    let whole = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::WholeOneHot,
            dimension: None,
        })
        .expect("whole one-hot measurement");

    assert_eq!(product.edit_locality.polarity_changed_coordinates_total, 64);
    assert_eq!(
        product
            .edit_locality
            .middle_factor_changed_coordinates_total,
        64
    );
    assert_eq!(product.edit_locality.lexical_changed_coordinates_total, 96);
    assert_eq!(
        factored.edit_locality.polarity_changed_coordinates_total,
        128
    );
    assert_eq!(
        factored
            .edit_locality
            .middle_factor_changed_coordinates_total,
        128
    );
    assert_eq!(
        factored.edit_locality.lexical_changed_coordinates_total,
        128
    );
    assert_eq!(whole.edit_locality.polarity_changed_coordinates_total, 128);
    assert_eq!(
        whole.edit_locality.middle_factor_changed_coordinates_total,
        128
    );
    assert_eq!(whole.edit_locality.lexical_changed_coordinates_total, 128);
}

#[test]
fn factored_controls_generalize_on_systematic_splits() {
    let report = quick_report();
    for (corpus, split, holdout_total) in [
        (
            CompositionalCorpusKind::Navigation,
            CompositionalSplitKind::LexicalRecombination,
            4,
        ),
        (
            CompositionalCorpusKind::Navigation,
            CompositionalSplitKind::CrossFeature,
            8,
        ),
        (
            CompositionalCorpusKind::Event,
            CompositionalSplitKind::LexicalRecombination,
            16,
        ),
        (
            CompositionalCorpusKind::Event,
            CompositionalSplitKind::CrossFeature,
            32,
        ),
    ] {
        let factored_one_hot = report
            .find_measurement(CompositionalMeasurementKey {
                corpus,
                split,
                encoding: CompositionalEncodingKind::FactoredOneHot,
                dimension: None,
            })
            .expect("factored one-hot");
        let factored_dense = report
            .find_measurement(CompositionalMeasurementKey {
                corpus,
                split,
                encoding: CompositionalEncodingKind::FactoredDense,
                dimension: Some(16),
            })
            .expect("factored dense");
        assert_eq!(
            factored_one_hot.holdout_accuracy.exact_correct,
            holdout_total
        );
        assert_eq!(
            factored_one_hot.holdout_accuracy.total_examples,
            holdout_total
        );
        assert_eq!(factored_dense.holdout_accuracy.exact_correct, holdout_total);
        assert_eq!(
            factored_dense.holdout_accuracy.total_examples,
            holdout_total
        );
    }
}

#[test]
fn whole_symbol_controls_fail_on_unseen_systematic_combinations() {
    let report = quick_report();
    for (corpus, split) in [
        (
            CompositionalCorpusKind::Navigation,
            CompositionalSplitKind::LexicalRecombination,
        ),
        (
            CompositionalCorpusKind::Navigation,
            CompositionalSplitKind::CrossFeature,
        ),
        (
            CompositionalCorpusKind::Event,
            CompositionalSplitKind::LexicalRecombination,
        ),
        (
            CompositionalCorpusKind::Event,
            CompositionalSplitKind::CrossFeature,
        ),
    ] {
        let whole_one_hot = report
            .find_measurement(CompositionalMeasurementKey {
                corpus,
                split,
                encoding: CompositionalEncodingKind::WholeOneHot,
                dimension: None,
            })
            .expect("whole one-hot");
        let whole_dense = report
            .find_measurement(CompositionalMeasurementKey {
                corpus,
                split,
                encoding: CompositionalEncodingKind::WholeDense,
                dimension: Some(16),
            })
            .expect("whole dense");
        assert_eq!(whole_one_hot.holdout_accuracy.exact_correct, 0);
        assert_eq!(whole_dense.holdout_accuracy.exact_correct, 0);
    }
}

#[test]
fn metric_and_storage_accounting_are_exact() {
    let report = quick_report();
    let navigation_product = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::ProductState,
            dimension: None,
        })
        .expect("navigation product");
    assert_eq!(navigation_product.payload_bits_per_example, 8);
    assert_eq!(navigation_product.parameter_bits, 5_376);
    assert_eq!(navigation_product.peak_temporary_bytes, 80);

    let navigation_factored = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Navigation,
            split: CompositionalSplitKind::Iid,
            encoding: CompositionalEncodingKind::FactoredOneHot,
            dimension: None,
        })
        .expect("navigation factored");
    assert_eq!(navigation_factored.payload_bits_per_example, 12);
    assert_eq!(navigation_factored.parameter_bits, 9_984);
    assert_eq!(navigation_factored.peak_temporary_bytes, 128);

    let event_whole = report
        .find_measurement(CompositionalMeasurementKey {
            corpus: CompositionalCorpusKind::Event,
            split: CompositionalSplitKind::CrossFeature,
            encoding: CompositionalEncodingKind::WholeOneHot,
            dimension: None,
        })
        .expect("event whole");
    assert_eq!(event_whole.payload_bits_per_example, 128);
    assert_eq!(event_whole.parameter_bits, 115_584);
    assert_eq!(event_whole.peak_temporary_bytes, 1_056);
}

#[test]
fn quick_report_is_held_and_classifies_semantic_only() {
    let report = quick_report();
    assert!(matches!(
        report.acceptance,
        CompositionalLanguageEncodingAcceptance::Held { .. }
    ));
    assert_eq!(
        report.decision.classification,
        CompositionalLanguageClassification::SemanticOnly
    );
    assert!(report.decision.factorization_useful);
    assert!(report.decision.semantic_only);
}
