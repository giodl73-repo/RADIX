use squarebit::{
    analyze_view_trace_corpus, parse_view_trace_corpus_text, serialize_view_trace_corpus_text,
    DimBit, OptimizationDirection, StateMatrix, StateViewOperation, ViewCorpusError,
    ViewCorpusTextError, ViewCorpusTextLimits, ViewCostMetric, ViewObjective, ViewTraceCorpus,
    ViewTraceOrigin, ViewTraceRecord, VIEW_TRACE_CORPUS_SCHEMA_VERSION,
};

fn state(value: u128) -> DimBit<3> {
    DimBit::new(value).unwrap()
}

fn limits() -> ViewCorpusTextLimits {
    ViewCorpusTextLimits {
        max_input_bytes: 16_384,
        max_records: 8,
        max_operations_per_trace: 32,
        max_total_operations: 128,
        max_metadata_bytes: 128,
    }
}

fn record(id: &str) -> ViewTraceRecord<3, 3> {
    ViewTraceRecord::new(
        id,
        ViewTraceOrigin::Captured,
        "capture://résumé/一",
        StateMatrix::new([state(0), state(3), state(7)]).unwrap(),
        vec![
            StateViewOperation::ReadRow { item: 1 },
            StateViewOperation::ReadPlane { dimension: 2 },
            StateViewOperation::ReplaceRow {
                item: 0,
                value: state(5),
            },
            StateViewOperation::ReplacePlane {
                dimension: 1,
                item_mask: 0b101,
            },
        ],
    )
    .unwrap()
}

fn corpus() -> ViewTraceCorpus<3, 3> {
    ViewTraceCorpus::new(
        "corpus-α",
        VIEW_TRACE_CORPUS_SCHEMA_VERSION,
        vec![record("trace-β")],
    )
    .unwrap()
}

#[test]
fn canonical_text_round_trips_every_operation_and_utf8_metadata() {
    let original = corpus();
    let text = serialize_view_trace_corpus_text(&original);
    assert!(text.starts_with("squarebit-view-corpus-v1\nshape 3 3\n"));
    assert!(text.ends_with("end-corpus\n"));
    assert!(!text.contains('\r'));
    assert!(text.contains("read-row 1\n"));
    assert!(text.contains("read-plane 2\n"));
    assert!(text.contains("replace-row 0 5\n"));
    assert!(text.contains("replace-plane 1 5\n"));

    let parsed = parse_view_trace_corpus_text::<3, 3>(&text, limits()).unwrap();
    assert_eq!(parsed, original);
    assert_eq!(serialize_view_trace_corpus_text(&parsed), text);
}

#[test]
fn crlf_transport_normalizes_back_to_canonical_lf() {
    let canonical = serialize_view_trace_corpus_text(&corpus());
    let crlf = canonical.replace('\n', "\r\n");
    let parsed = parse_view_trace_corpus_text::<3, 3>(&crlf, limits()).unwrap();
    assert_eq!(serialize_view_trace_corpus_text(&parsed), canonical);
}

#[test]
fn parsed_corpus_remains_analyzable() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let parsed = parse_view_trace_corpus_text::<3, 3>(&text, limits()).unwrap();
    let objectives = [ViewObjective {
        metric: ViewCostMetric::CacheMisses,
        direction: OptimizationDirection::Minimize,
    }];
    let analysis = analyze_view_trace_corpus(&parsed, &objectives).unwrap();
    assert_eq!(analysis.trace_count, 1);
    assert_eq!(analysis.total_operations, 4);
    assert!(!analysis.frontier.is_empty());
}

#[test]
fn invalid_and_input_byte_limits_fail_before_parsing() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let mut invalid = limits();
    invalid.max_input_bytes = 0;
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(&text, invalid),
        Err(ViewCorpusTextError::InvalidLimits)
    );

    let mut too_small = limits();
    too_small.max_input_bytes = text.len() - 1;
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(&text, too_small),
        Err(ViewCorpusTextError::InputTooLarge {
            bytes: text.len(),
            maximum: text.len() - 1
        })
    );
}

#[test]
fn record_operation_and_metadata_limits_are_independent() {
    let two = ViewTraceCorpus::new("two", 1, vec![record("first"), record("second")]).unwrap();
    let two_text = serialize_view_trace_corpus_text(&two);
    let mut record_limit = limits();
    record_limit.max_records = 1;
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(&two_text, record_limit),
        Err(ViewCorpusTextError::RecordLimit {
            records: 2,
            maximum: 1
        })
    );

    let one_text = serialize_view_trace_corpus_text(&corpus());
    let mut per_trace = limits();
    per_trace.max_operations_per_trace = 3;
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(&one_text, per_trace),
        Err(ViewCorpusTextError::OperationLimit {
            operations: 4,
            maximum: 3
        })
    );

    let mut total = limits();
    total.max_total_operations = 7;
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(&two_text, total),
        Err(ViewCorpusTextError::TotalOperationLimit {
            operations: 8,
            maximum: 7
        })
    );

    let mut metadata = limits();
    metadata.max_metadata_bytes = 3;
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&one_text, metadata),
        Err(ViewCorpusTextError::MetadataLimit { maximum: 3, .. })
    ));
}

#[test]
fn shape_counts_trailing_input_and_final_newline_are_strict() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let wrong_shape = text.replacen("shape 3 3", "shape 2 3", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&wrong_shape, limits()),
        Err(ViewCorpusTextError::ShapeMismatch {
            items: 2,
            expected_items: 3,
            ..
        })
    ));

    let wrong_count = text.replacen("operations 4", "operations 3", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&wrong_count, limits()),
        Err(ViewCorpusTextError::UnexpectedLine { .. })
    ));

    let trailing = format!("{text}extra\n");
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&trailing, limits()),
        Err(ViewCorpusTextError::UnexpectedLine { .. })
    ));

    let no_newline = text.strip_suffix('\n').unwrap();
    assert_eq!(
        parse_view_trace_corpus_text::<3, 3>(no_newline, limits()),
        Err(ViewCorpusTextError::MissingFinalNewline)
    );
}

#[test]
fn noncanonical_numbers_hex_and_unknown_operations_fail() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let decimal = text.replacen("shape 3 3", "shape 03 3", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&decimal, limits()),
        Err(ViewCorpusTextError::NonCanonicalNumber { line: 2 })
    ));

    let row_hex = text.replacen("rows 0 3 7", "rows 00 3 7", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&row_hex, limits()),
        Err(ViewCorpusTextError::NonCanonicalNumber { .. })
    ));

    let uppercase_metadata = text.replacen("636f727075732dceb1", "636F727075732dceb1", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&uppercase_metadata, limits()),
        Err(ViewCorpusTextError::InvalidHex { line: 3 })
    ));

    let unknown = text.replacen("read-row 1", "touch-row 1", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&unknown, limits()),
        Err(ViewCorpusTextError::UnexpectedLine { .. })
    ));
}

#[test]
fn invalid_utf8_state_addresses_masks_and_duplicate_ids_fail_typed_checks() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let invalid_utf8 = text.replacen("636f727075732dceb1", "ff", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&invalid_utf8, limits()),
        Err(ViewCorpusTextError::InvalidMetadataUtf8 { line: 3 })
    ));

    let invalid_state = text.replacen("rows 0 3 7", "rows 8 3 7", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&invalid_state, limits()),
        Err(ViewCorpusTextError::InvalidState { .. })
    ));

    let invalid_address = text.replacen("read-row 1", "read-row 3", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&invalid_address, limits()),
        Err(ViewCorpusTextError::Corpus(ViewCorpusError::Program(_)))
    ));

    let invalid_mask = text.replacen("replace-plane 1 5", "replace-plane 1 8", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&invalid_mask, limits()),
        Err(ViewCorpusTextError::Corpus(ViewCorpusError::Program(_)))
    ));

    let two = ViewTraceCorpus::new("two", 1, vec![record("first"), record("second")]).unwrap();
    let duplicate = serialize_view_trace_corpus_text(&two).replacen(
        "trace-id 7365636f6e64",
        "trace-id 6669727374",
        1,
    );
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&duplicate, limits()),
        Err(ViewCorpusTextError::Corpus(
            ViewCorpusError::DuplicateTraceId { .. }
        ))
    ));
}

#[test]
fn odd_hex_numeric_overflow_and_spacing_are_rejected() {
    let text = serialize_view_trace_corpus_text(&corpus());
    let odd_metadata = text.replacen("corpus-id 636f727075732dceb1", "corpus-id abc", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&odd_metadata, limits()),
        Err(ViewCorpusTextError::InvalidHex { line: 3 })
    ));

    let overflow = text.replacen(
        "rows 0 3 7",
        "rows 100000000000000000000000000000000 3 7",
        1,
    );
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&overflow, limits()),
        Err(ViewCorpusTextError::InvalidHex { .. })
    ));

    let spacing = text.replacen("shape 3 3", "shape  3 3", 1);
    assert!(matches!(
        parse_view_trace_corpus_text::<3, 3>(&spacing, limits()),
        Err(ViewCorpusTextError::UnexpectedLine { line: 2, .. })
    ));
}
