use squarebit::{
    trace_axis_additive_matvec, trace_axis_interaction_matvec, trace_grouped_axis_dot,
    trace_grouped_interaction_dot, trace_grouped_lookup_dot, trace_grouped_packed_bitplane_dot,
    trace_lookup_matvec, trace_uniform_int2_matvec, AxisAdditiveCodebook, DimBit,
    FourStateCodebook, LlmQuantizationError, UniformInt2Codebook,
};

fn index(value: u128) -> DimBit<2> {
    DimBit::new(value).expect("fixture index is a Squarebit")
}

#[test]
fn one_squarebit_is_one_two_bit_index_not_one_four_bit_index() {
    assert_eq!(1_usize << 2, 4);
    assert_eq!(1_usize << 4, 16);
    assert_eq!(4 * 4, 16, "independent two-bit K and V indices");
}

#[test]
fn parallelogram_codebook_has_exact_axis_decomposition() {
    let unrestricted = FourStateCodebook::new([-3, -1, 5, 7]);
    let additive = unrestricted.try_axis_additive().unwrap();

    assert_eq!(additive.base, -3);
    assert_eq!(additive.x_delta, 2);
    assert_eq!(additive.y_delta, 8);
    for value in 0..4 {
        let squarebit = index(value);
        assert_eq!(
            additive.reconstruct(squarebit).unwrap(),
            unrestricted.reconstruct(squarebit)
        );
    }
}

#[test]
fn nonseparable_codebook_requires_and_receives_interaction() {
    let unrestricted = FourStateCodebook::new([-3, -1, 5, 8]);

    assert_eq!(
        unrestricted.try_axis_additive(),
        Err(LlmQuantizationError::NonSeparableCodebook)
    );
    let interaction = unrestricted.try_axis_interaction().unwrap();
    assert_eq!(interaction.xy_delta, 1);
    for value in 0..4 {
        let squarebit = index(value);
        assert_eq!(
            interaction.reconstruct(squarebit).unwrap(),
            unrestricted.reconstruct(squarebit)
        );
    }
}

#[test]
fn uniform_int2_is_an_axis_additive_subset() {
    let uniform = UniformInt2Codebook { zero: -3, step: 2 };
    let unrestricted = uniform.try_unrestricted().unwrap();
    let additive = unrestricted.try_axis_additive().unwrap();

    assert_eq!(unrestricted.entries(), [-3, -1, 1, 3]);
    assert_eq!(additive.x_delta, 2);
    assert_eq!(additive.y_delta, 4);
}

#[test]
fn arbitrary_lookup_and_interaction_matvecs_agree_with_exact_costs() {
    let indices = [
        [index(0), index(1), index(2)],
        [index(3), index(2), index(1)],
    ];
    let activations = [2, -3, 4];
    let unrestricted = FourStateCodebook::new([-5, -1, 2, 7]);
    let interaction = unrestricted.try_axis_interaction().unwrap();

    let lookup = trace_lookup_matvec(&indices, &activations, unrestricted).unwrap();
    let expanded = trace_axis_interaction_matvec(&indices, &activations, interaction).unwrap();

    assert_eq!(lookup.output, [1, 4]);
    assert_eq!(expanded.output, lookup.output);
    assert_eq!(lookup.cost.index_reads, 6);
    assert_eq!(lookup.cost.lookup_reads, 6);
    assert_eq!(lookup.cost.activation_multiplications, 6);
    assert_eq!(lookup.cost.accumulator_additions, 6);
    assert_eq!(expanded.cost.axis_tests, 12);
    assert_eq!(expanded.cost.interaction_evaluations, 6);
    assert_eq!(expanded.cost.conditional_additions, 7);
    assert_eq!(expanded.cost.lookup_reads, 0);
}

#[test]
fn every_two_by_two_uniform_matrix_agrees_across_all_lowerings() {
    let uniform = UniformInt2Codebook { zero: -3, step: 2 };
    let unrestricted = uniform.try_unrestricted().unwrap();
    let additive = unrestricted.try_axis_additive().unwrap();
    let interaction = unrestricted.try_axis_interaction().unwrap();
    let activations = [-3, 5];

    for packed in 0_u128..256 {
        let indices = [
            [index(packed & 3), index((packed >> 2) & 3)],
            [index((packed >> 4) & 3), index((packed >> 6) & 3)],
        ];
        let lookup = trace_lookup_matvec(&indices, &activations, unrestricted).unwrap();
        let axis = trace_axis_additive_matvec(&indices, &activations, additive).unwrap();
        let expanded = trace_axis_interaction_matvec(&indices, &activations, interaction).unwrap();
        let packed_int2 = trace_uniform_int2_matvec(&indices, &activations, uniform).unwrap();

        assert_eq!(axis.output, lookup.output);
        assert_eq!(expanded.output, lookup.output);
        assert_eq!(packed_int2.output, lookup.output);
    }
}

#[test]
fn coefficient_and_reconstruction_overflow_fail_closed() {
    let unrepresentable_delta = FourStateCodebook::new([i64::MIN, i64::MAX, 0, 0]);
    assert_eq!(
        unrepresentable_delta.try_axis_interaction(),
        Err(LlmQuantizationError::ArithmeticOverflow)
    );

    let overflowing_axis = AxisAdditiveCodebook {
        base: i64::MAX,
        x_delta: 1,
        y_delta: 0,
    };
    assert_eq!(
        overflowing_axis.reconstruct(index(1)),
        Err(LlmQuantizationError::ArithmeticOverflow)
    );

    let overflowing_uniform = UniformInt2Codebook {
        zero: i64::MAX,
        step: 1,
    };
    assert_eq!(
        overflowing_uniform.try_unrestricted(),
        Err(LlmQuantizationError::ArithmeticOverflow)
    );
}

#[test]
fn every_length_four_uniform_group_agrees_with_equal_strength_bitplanes() {
    let unrestricted = FourStateCodebook::new([-3, -1, 1, 3]);
    let additive = unrestricted.try_axis_additive().unwrap();
    let activations = [-3, 5, -7, 11];

    for packed_vector in 0_u8..=u8::MAX {
        let packed = [
            packed_vector & 3,
            (packed_vector >> 2) & 3,
            (packed_vector >> 4) & 3,
            (packed_vector >> 6) & 3,
        ];
        let indices = packed.map(|value| index(u128::from(value)));
        let direct = trace_grouped_lookup_dot(&indices, &activations, unrestricted).unwrap();
        let axis = trace_grouped_axis_dot(&indices, &activations, additive).unwrap();
        let bitplane = trace_grouped_packed_bitplane_dot(&packed, &activations, additive).unwrap();

        assert_eq!(axis.result, direct.result);
        assert_eq!(bitplane.result, direct.result);
        assert_eq!(
            axis.cost.activation_sum_additions,
            bitplane.cost.activation_sum_additions
        );
        assert_eq!(axis.cost.coefficient_multiplications, 3);
        assert_eq!(bitplane.cost.coefficient_multiplications, 3);
        assert_eq!(axis.cost.result_additions, bitplane.cost.result_additions);
        assert_eq!(axis.cost.axis_tests, bitplane.cost.packed_bit_extractions);
    }
}

#[test]
fn nonseparable_grouped_interaction_matches_direct_lookup() {
    let unrestricted = FourStateCodebook::new([-5, -1, 2, 8]);
    let interaction = unrestricted.try_axis_interaction().unwrap();
    let indices = [index(0), index(1), index(2), index(3)];
    let activations = [-3, 5, -7, 11];

    let direct = trace_grouped_lookup_dot(&indices, &activations, unrestricted).unwrap();
    let grouped = trace_grouped_interaction_dot(&indices, &activations, interaction).unwrap();

    assert_eq!(grouped.result, direct.result);
    assert_eq!(direct.result, 84);
    assert_eq!(grouped.cost.squarebit_index_reads, 4);
    assert_eq!(grouped.cost.axis_tests, 8);
    assert_eq!(grouped.cost.interaction_evaluations, 4);
    assert_eq!(grouped.cost.activation_sum_additions, 9);
    assert_eq!(grouped.cost.coefficient_multiplications, 4);
    assert_eq!(grouped.cost.result_additions, 4);
}

#[test]
fn coordinate_density_changes_subset_work_but_not_fixed_group_work() {
    let codebook = FourStateCodebook::new([-3, -1, 1, 3])
        .try_axis_additive()
        .unwrap();
    let activations = [1, 2, 3, 4];
    let zeros = [index(0); 4];
    let corners = [index(3); 4];

    let zero_trace = trace_grouped_axis_dot(&zeros, &activations, codebook).unwrap();
    let corner_trace = trace_grouped_axis_dot(&corners, &activations, codebook).unwrap();

    assert_eq!(zero_trace.cost.activation_sum_additions, 4);
    assert_eq!(corner_trace.cost.activation_sum_additions, 12);
    assert_eq!(zero_trace.cost.axis_tests, 8);
    assert_eq!(corner_trace.cost.axis_tests, 8);
    assert_eq!(zero_trace.cost.coefficient_multiplications, 3);
    assert_eq!(corner_trace.cost.coefficient_multiplications, 3);
}

#[test]
fn invalid_packed_indices_and_empty_groups_fail_before_a_trace() {
    let codebook = FourStateCodebook::new([-3, -1, 1, 3])
        .try_axis_additive()
        .unwrap();
    assert_eq!(
        trace_grouped_packed_bitplane_dot(&[0, 4], &[1, 2], codebook),
        Err(LlmQuantizationError::InvalidPackedIndex { value: 4 })
    );

    let empty_indices: [DimBit<2>; 0] = [];
    let empty_activations: [i64; 0] = [];
    assert_eq!(
        trace_grouped_axis_dot(&empty_indices, &empty_activations, codebook),
        Err(LlmQuantizationError::EmptyGroup)
    );
    assert_eq!(
        trace_grouped_lookup_dot(
            &empty_indices,
            &empty_activations,
            FourStateCodebook::new([0; 4])
        ),
        Err(LlmQuantizationError::EmptyGroup)
    );
}

#[test]
fn grouped_dot_overflow_fails_closed() {
    let indices = [index(0); 3];
    let activations = [i64::MAX; 3];
    let unrestricted = FourStateCodebook::new([i64::MAX; 4]);
    let additive = unrestricted.try_axis_additive().unwrap();

    assert_eq!(
        trace_grouped_lookup_dot(&indices, &activations, unrestricted),
        Err(LlmQuantizationError::ArithmeticOverflow)
    );
    assert_eq!(
        trace_grouped_axis_dot(&indices, &activations, additive),
        Err(LlmQuantizationError::ArithmeticOverflow)
    );
}
