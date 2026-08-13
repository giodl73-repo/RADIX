use squarebit::{
    QuantityKind, SiDimension, SourceMergePolicy, SquareWord, TaggedQuantity32,
    TaggedQuantityEnvelope, TaggedQuantityError, TaggedQuantityRegistry, TaggedSource, TaggedUnit,
};

const REGISTRY: TaggedQuantityRegistry = TaggedQuantityRegistry;

#[test]
fn signed_value_and_descriptor_round_trip_through_squareword() {
    for value in [i32::MIN, -27_315, -1, 0, 1, 27_315, i32::MAX] {
        let tagged = TaggedQuantity32::new(
            value,
            TaggedUnit::CentidegreeCelsiusPoint,
            TaggedSource::SourceB,
            REGISTRY,
        );
        let word: SquareWord<32> = tagged.to_squareword();
        assert_eq!(
            TaggedQuantity32::from_squareword(word, REGISTRY).unwrap(),
            tagged
        );
        assert_eq!(word.y().value(), u128::from(tagged.descriptor_id().value()));
    }
}

#[test]
fn descriptors_separate_dimension_kind_unit_and_source() {
    let length = REGISTRY.descriptor(TaggedUnit::Metre, TaggedSource::SourceA);
    let point = REGISTRY.descriptor(TaggedUnit::CentidegreeCelsiusPoint, TaggedSource::SourceA);
    let interval = REGISTRY.descriptor(
        TaggedUnit::CentidegreeCelsiusInterval,
        TaggedSource::SourceA,
    );
    assert_eq!(length.dimension, SiDimension::LENGTH);
    assert_eq!(point.dimension, SiDimension::TEMPERATURE);
    assert_eq!(point.dimension, interval.dimension);
    assert_eq!(point.kind, QuantityKind::TemperaturePoint);
    assert_eq!(interval.kind, QuantityKind::TemperatureInterval);
    assert_ne!(point.id, interval.id);
}

#[test]
fn exact_length_conversions_round_trip_and_rounding_is_rejected() {
    for metres in -10_000..=10_000 {
        let source =
            TaggedQuantity32::new(metres, TaggedUnit::Metre, TaggedSource::SourceA, REGISTRY);
        let millimetres = source.convert_to(TaggedUnit::Millimetre, REGISTRY).unwrap();
        assert_eq!(millimetres.value(), metres * 1_000);
        assert_eq!(
            millimetres.convert_to(TaggedUnit::Metre, REGISTRY).unwrap(),
            source
        );
    }

    let one_millimetre =
        TaggedQuantity32::new(1, TaggedUnit::Millimetre, TaggedSource::SourceA, REGISTRY);
    assert!(matches!(
        one_millimetre.convert_to(TaggedUnit::Centimetre, REGISTRY),
        Err(TaggedQuantityError::NonIntegralConversion { .. })
    ));
}

#[test]
fn celsius_points_use_offset_but_intervals_do_not() {
    let freezing_celsius = TaggedQuantity32::new(
        0,
        TaggedUnit::CentidegreeCelsiusPoint,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let freezing_kelvin = freezing_celsius
        .convert_to(TaggedUnit::CentikelvinPoint, REGISTRY)
        .unwrap();
    assert_eq!(freezing_kelvin.value(), 27_315);
    assert_eq!(
        freezing_kelvin
            .convert_to(TaggedUnit::CentidegreeCelsiusPoint, REGISTRY)
            .unwrap(),
        freezing_celsius
    );

    let interval = TaggedQuantity32::new(
        500,
        TaggedUnit::CentidegreeCelsiusInterval,
        TaggedSource::SourceA,
        REGISTRY,
    );
    assert_eq!(
        interval
            .convert_to(TaggedUnit::CentikelvinInterval, REGISTRY)
            .unwrap()
            .value(),
        500
    );
}

#[test]
fn compatible_values_combine_after_lookup_conversion() {
    let metres = TaggedQuantity32::new(2, TaggedUnit::Metre, TaggedSource::SourceA, REGISTRY);
    let centimetres =
        TaggedQuantity32::new(50, TaggedUnit::Centimetre, TaggedSource::SourceA, REGISTRY);
    let sum = metres
        .checked_add(centimetres, SourceMergePolicy::RequireSame, REGISTRY)
        .unwrap();
    assert_eq!(sum.quantity.value(), 2_500);
    assert_eq!(
        sum.quantity.descriptor(REGISTRY).unwrap().unit,
        TaggedUnit::Millimetre
    );
}

#[test]
fn temperature_point_and_interval_rules_are_distinct() {
    let twenty_celsius = TaggedQuantity32::new(
        2_000,
        TaggedUnit::CentidegreeCelsiusPoint,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let five_degree_interval = TaggedQuantity32::new(
        500,
        TaggedUnit::CentikelvinInterval,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let warmed = twenty_celsius
        .checked_add(
            five_degree_interval,
            SourceMergePolicy::RequireSame,
            REGISTRY,
        )
        .unwrap();
    assert_eq!(warmed.quantity.value(), 2_500);
    assert_eq!(
        warmed.quantity.descriptor(REGISTRY).unwrap().unit,
        TaggedUnit::CentidegreeCelsiusPoint
    );

    let five_celsius = TaggedQuantity32::new(
        500,
        TaggedUnit::CentidegreeCelsiusPoint,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let difference = twenty_celsius
        .checked_sub(five_celsius, SourceMergePolicy::RequireSame, REGISTRY)
        .unwrap();
    assert_eq!(difference.quantity.value(), 1_500);
    assert_eq!(
        difference.quantity.descriptor(REGISTRY).unwrap().kind,
        QuantityKind::TemperatureInterval
    );
    assert_eq!(
        twenty_celsius.checked_add(five_celsius, SourceMergePolicy::RequireSame, REGISTRY),
        Err(TaggedQuantityError::PointPlusPoint)
    );
}

#[test]
fn incompatible_dimensions_fail_before_numeric_combination() {
    let metre = TaggedQuantity32::new(1, TaggedUnit::Metre, TaggedSource::SourceA, REGISTRY);
    let temperature = TaggedQuantity32::new(
        1,
        TaggedUnit::CentikelvinPoint,
        TaggedSource::SourceA,
        REGISTRY,
    );
    assert!(matches!(
        metre.checked_add(temperature, SourceMergePolicy::RequireSame, REGISTRY),
        Err(TaggedQuantityError::IncompatibleDimensions { .. })
    ));
}

#[test]
fn source_policies_are_explicit_and_auditable() {
    let left = TaggedQuantity32::new(
        1_000,
        TaggedUnit::Millimetre,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let right = TaggedQuantity32::new(1, TaggedUnit::Metre, TaggedSource::SourceB, REGISTRY);
    assert!(matches!(
        left.checked_add(right, SourceMergePolicy::RequireSame, REGISTRY),
        Err(TaggedQuantityError::SourceMismatch { .. })
    ));

    let derived = left
        .checked_add(right, SourceMergePolicy::Derive, REGISTRY)
        .unwrap();
    assert_eq!(derived.quantity.value(), 2_000);
    assert_eq!(derived.provenance.result, TaggedSource::DerivedAB);
    assert!(derived.provenance.combined);

    let preserved = left
        .checked_add(right, SourceMergePolicy::PreserveLeft, REGISTRY)
        .unwrap();
    assert_eq!(preserved.provenance.result, TaggedSource::SourceA);
    assert_eq!(preserved.provenance.discarded, Some(TaggedSource::SourceB));
}

#[test]
fn checked_arithmetic_and_descriptor_resolution_fail_closed() {
    let maximum = TaggedQuantity32::new(
        i32::MAX,
        TaggedUnit::Millimetre,
        TaggedSource::SourceA,
        REGISTRY,
    );
    let one = TaggedQuantity32::new(1, TaggedUnit::Millimetre, TaggedSource::SourceA, REGISTRY);
    assert_eq!(
        maximum.checked_add(one, SourceMergePolicy::RequireSame, REGISTRY),
        Err(TaggedQuantityError::NumericOverflow)
    );

    let invalid = SquareWord::<32>::new(0, u128::from(u32::MAX)).unwrap();
    assert!(matches!(
        TaggedQuantity32::from_squareword(invalid, REGISTRY),
        Err(TaggedQuantityError::UnknownDescriptor { .. })
    ));
}

#[test]
fn persisted_words_are_bound_to_registry_identity_and_version() {
    let tagged =
        TaggedQuantity32::new(123, TaggedUnit::Centimetre, TaggedSource::SourceA, REGISTRY);
    let envelope = tagged.to_envelope();
    assert_eq!(
        TaggedQuantity32::from_envelope(envelope, REGISTRY).unwrap(),
        tagged
    );

    let wrong_version = TaggedQuantityEnvelope {
        registry_version: envelope.registry_version + 1,
        ..envelope
    };
    assert!(matches!(
        TaggedQuantity32::from_envelope(wrong_version, REGISTRY),
        Err(TaggedQuantityError::RegistryMismatch { .. })
    ));
}
