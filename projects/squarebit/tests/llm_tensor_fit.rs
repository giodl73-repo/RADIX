use squarebit::{
    fit_four_levels, fit_four_levels_oracle, fit_optimal_additive_levels,
    fit_optimal_additive_levels_instrumented, fit_optimal_additive_levels_oracle,
    project_additive_codebook, stratified_ordinals, AdditiveFitFace, LlmTensorFitError,
    OptimalAdditiveFit,
};

fn assert_close(left: f64, right: f64) {
    assert!((left - right).abs() < 1.0e-12, "{left} != {right}");
}

fn assert_array_close(left: [f64; 4], right: [f64; 4]) {
    for (actual, expected) in left.into_iter().zip(right) {
        assert_close(actual, expected);
    }
}

fn assert_additive_equivalent(left: &OptimalAdditiveFit, right: &OptimalAdditiveFit) {
    assert_eq!(left.face, right.face);
    assert_eq!(left.boundaries, right.boundaries);
    assert_eq!(left.counts, right.counts);
    let span = (left.levels[3] - left.levels[0])
        .abs()
        .max((right.levels[3] - right.levels[0]).abs())
        .max(f64::MIN_POSITIVE);
    for (left_level, right_level) in left.levels.into_iter().zip(right.levels) {
        let tolerance = f64::EPSILON * 4096.0 * span;
        assert!(
            (left_level - right_level).abs() <= tolerance,
            "{left_level:.17e} != {right_level:.17e}"
        );
    }
    let count = f64::from(u32::try_from(left.counts.iter().sum::<usize>()).unwrap());
    let tolerance = f64::EPSILON
        * 4096.0
        * left
            .squared_error
            .abs()
            .max(right.squared_error.abs())
            .max(span * span * count)
            .max(f64::MIN_POSITIVE);
    assert!((left.squared_error - right.squared_error).abs() <= tolerance);
    assert!((left.reassigned_squared_error - right.reassigned_squared_error).abs() <= tolerance);
}

#[test]
fn exact_four_clusters_recover_zero_error_and_boundaries() {
    let values = [0.0, 0.0, 10.0, 10.0, 20.0, 20.0, 30.0, 30.0];
    let fit = fit_four_levels(&values).unwrap();

    assert_eq!(fit.boundaries, [2, 4, 6]);
    assert_eq!(fit.counts, [2, 2, 2, 2]);
    assert_array_close(fit.means, [0.0, 10.0, 20.0, 30.0]);
    assert_close(fit.squared_error, 0.0);
}

#[test]
fn repeated_value_ties_choose_lexicographically_first_partition() {
    let values = [7.0; 8];
    let fit = fit_four_levels(&values).unwrap();

    assert_eq!(fit.boundaries, [1, 2, 3]);
    assert_eq!(fit.counts, [1, 1, 1, 5]);
    assert_array_close(fit.means, [7.0; 4]);
}

#[test]
fn separable_levels_have_zero_projection_penalty() {
    let values = [-5.0, -5.0, -1.0, -1.0, 4.0, 4.0, 8.0, 8.0];
    let fit = fit_four_levels(&values).unwrap();
    let projection = project_additive_codebook(&values, &fit).unwrap();

    assert_close(projection.normalized_residual, 0.0);
    assert_array_close(projection.levels, fit.means);
    assert_close(projection.fixed_assignment_squared_error, 0.0);
    assert_close(projection.reassigned_squared_error, 0.0);
}

#[test]
fn asymmetric_levels_have_positive_bounded_projection_penalty() {
    let values = [-5.0, -5.0, -1.0, -1.0, 2.0, 2.0, 8.0, 8.0];
    let fit = fit_four_levels(&values).unwrap();
    let projection = project_additive_codebook(&values, &fit).unwrap();

    assert!(projection.normalized_residual > 0.0);
    assert!(projection.fixed_assignment_squared_error >= fit.squared_error);
    assert!(projection.reassigned_squared_error <= projection.fixed_assignment_squared_error);
    assert!(projection.reassigned_squared_error >= fit.squared_error);
    let identity =
        projection.levels[0] + projection.levels[3] - projection.levels[1] - projection.levels[2];
    assert!(identity.abs() < 1.0e-12);
}

#[test]
fn stratified_positions_include_endpoints_and_remove_duplicates() {
    assert_eq!(stratified_ordinals(100, 5).unwrap(), [0, 24, 49, 74, 99]);
    assert_eq!(stratified_ordinals(3, 8).unwrap(), [0, 1, 2]);
    assert_eq!(stratified_ordinals(10, 1).unwrap(), [0]);
}

#[test]
fn invalid_fit_and_sampling_inputs_fail_typed_checks() {
    assert_eq!(
        fit_four_levels(&[1.0, 2.0, 3.0]),
        Err(LlmTensorFitError::TooFewValues { count: 3 })
    );
    assert_eq!(
        fit_four_levels(&[0.0, 1.0, 2.0, f64::NAN]),
        Err(LlmTensorFitError::NonFiniteValue)
    );
    assert_eq!(stratified_ordinals(0, 4), Err(LlmTensorFitError::NoGroups));
    assert_eq!(
        stratified_ordinals(4, 0),
        Err(LlmTensorFitError::InvalidSampleCount)
    );
}

#[test]
fn exact_additive_levels_recover_the_interior_global_optimum() {
    let values = [-4.0, -4.0, -1.0, -1.0, 1.0, 1.0, 4.0, 4.0];
    let fit = fit_optimal_additive_levels(&values).unwrap();

    assert_eq!(fit.boundaries, [2, 4, 6]);
    assert_eq!(fit.face, AdditiveFitFace::Interior);
    assert_array_close(fit.levels, [-4.0, -1.0, 1.0, 4.0]);
    assert_close(fit.squared_error, 0.0);
    assert_close(fit.reassigned_squared_error, 0.0);
}

#[test]
fn coincident_level_data_retain_zero_error_with_unused_levels_allowed() {
    let middle = fit_optimal_additive_levels(&[-3.0, -3.0, 0.0, 0.0, 0.0, 0.0, 3.0, 3.0]).unwrap();
    let paired =
        fit_optimal_additive_levels(&[-2.0, -2.0, -2.0, -2.0, 2.0, 2.0, 2.0, 2.0]).unwrap();
    let vertex = fit_optimal_additive_levels(&[5.0; 8]).unwrap();

    assert!(middle.face <= AdditiveFitFace::AllCoincident);
    assert!(paired.face <= AdditiveFitFace::AllCoincident);
    assert_eq!(vertex.face, AdditiveFitFace::AllCoincident);
    assert_close(middle.squared_error, 0.0);
    assert_close(paired.squared_error, 0.0);
    assert_close(vertex.squared_error, 0.0);
}

#[test]
fn constrained_optimum_brackets_unrestricted_and_projected_controls() {
    let values = [-7.0, -5.0, -4.0, -1.0, 0.0, 2.0, 7.0, 11.0];
    let unrestricted = fit_four_levels(&values).unwrap();
    let projected = project_additive_codebook(&values, &unrestricted).unwrap();
    let additive = fit_optimal_additive_levels(&values).unwrap();
    let tolerance = 1.0e-10;

    assert!(additive.squared_error + tolerance >= unrestricted.squared_error);
    assert!(additive.reassigned_squared_error <= projected.reassigned_squared_error + tolerance);
    assert_close(additive.squared_error, additive.reassigned_squared_error);
}

#[test]
fn analytic_optimum_is_no_worse_than_independent_parameter_grid() {
    let values = [-5.0, -3.0, -1.5, -0.5, 0.25, 2.0, 4.0, 8.0];
    let fit = fit_optimal_additive_levels(&values).unwrap();
    let mut grid_best = f64::INFINITY;
    for midpoint_step in -16..=16 {
        let midpoint = f64::from(midpoint_step) * 0.5;
        for outer_step in 0..=24 {
            let outer = f64::from(outer_step) * 0.5;
            for inner_step in 0..=outer_step {
                let inner = f64::from(inner_step) * 0.5;
                let levels = [
                    midpoint - outer,
                    midpoint - inner,
                    midpoint + inner,
                    midpoint + outer,
                ];
                let error = values
                    .iter()
                    .map(|value| {
                        levels
                            .iter()
                            .map(|level| (value - level).powi(2))
                            .min_by(f64::total_cmp)
                            .unwrap()
                    })
                    .sum::<f64>();
                grid_best = grid_best.min(error);
            }
        }
    }
    assert!(fit.squared_error <= grid_best + 1.0e-10);
}

#[test]
fn additive_fit_is_offset_and_positive_scale_equivariant() {
    let values = [-6.0, -4.0, -1.0, 0.0, 2.0, 3.0, 7.0, 9.0];
    let fit = fit_optimal_additive_levels(&values).unwrap();
    let transformed = values.map(|value| 3.0 * value + 11.0);
    let transformed_fit = fit_optimal_additive_levels(&transformed).unwrap();

    assert_eq!(fit.boundaries, transformed_fit.boundaries);
    assert_eq!(fit.face, transformed_fit.face);
    for (level, transformed_level) in fit.levels.into_iter().zip(transformed_fit.levels) {
        assert_close(3.0 * level + 11.0, transformed_level);
    }
    assert_close(9.0 * fit.squared_error, transformed_fit.squared_error);
}

#[test]
fn additive_fit_remains_exact_under_large_common_offsets() {
    let values = [-6.0, -4.0, -1.0, 0.0, 2.0, 3.0, 7.0, 9.0];
    let baseline = fit_optimal_additive_levels(&values).unwrap();
    let shifted_values = values.map(|value| value + 1.0e12);
    let shifted = fit_optimal_additive_levels(&shifted_values).unwrap();
    let shifted_oracle = fit_optimal_additive_levels_oracle(&shifted_values).unwrap();

    assert_additive_equivalent(&shifted, &shifted_oracle);
    assert_eq!(baseline.face, shifted.face);
    assert_eq!(baseline.boundaries, shifted.boundaries);
    assert_eq!(baseline.counts, shifted.counts);
    for (baseline_level, shifted_level) in baseline.levels.into_iter().zip(shifted.levels) {
        assert!((baseline_level - (shifted_level - 1.0e12)).abs() < 1.0e-3);
    }
    assert!((baseline.squared_error - shifted.squared_error).abs() < 1.0e-8);
    assert!((shifted.squared_error - shifted.reassigned_squared_error).abs() < 1.0e-8);
}

#[test]
fn additive_ties_are_deterministic_and_invalid_inputs_fail() {
    let fit = fit_optimal_additive_levels(&[7.0; 8]).unwrap();
    assert_eq!(fit.boundaries, [8, 8, 8]);
    assert_eq!(fit.counts, [8, 0, 0, 0]);
    assert_eq!(
        fit_optimal_additive_levels(&[1.0, 2.0, 3.0]),
        Err(LlmTensorFitError::TooFewValues { count: 3 })
    );
    assert_eq!(
        fit_optimal_additive_levels(&[0.0, 1.0, f64::INFINITY, 3.0]),
        Err(LlmTensorFitError::NonFiniteValue)
    );
}

#[test]
fn unrestricted_dp_matches_its_cubic_owner() {
    let fixtures = [
        vec![7.0; 8],
        vec![-4.0, -4.0, -1.0, -1.0, 1.0, 1.0, 4.0, 4.0],
        vec![-20.0, -2.0, -1.0, 0.0, 0.0, 1.0, 2.0, 30.0],
    ];
    for values in fixtures {
        assert_eq!(
            fit_four_levels(&values).unwrap(),
            fit_four_levels_oracle(&values).unwrap()
        );
    }
}

fn enumerate_multisets(
    alphabet: &[f64],
    remaining: usize,
    minimum_index: usize,
    values: &mut Vec<f64>,
    checked: &mut usize,
) {
    if remaining == 0 {
        let scalable = fit_optimal_additive_levels(values).unwrap();
        let oracle = fit_optimal_additive_levels_oracle(values).unwrap();
        assert_eq!(
            (scalable.face, scalable.boundaries),
            (oracle.face, oracle.boundaries),
            "multiset={values:?}; scalable={scalable:?}; oracle={oracle:?}"
        );
        assert_additive_equivalent(&scalable, &oracle);
        assert_eq!(
            fit_four_levels(values).unwrap(),
            fit_four_levels_oracle(values).unwrap()
        );
        *checked += 1;
        return;
    }
    for index in minimum_index..alphabet.len() {
        values.push(alphabet[index]);
        enumerate_multisets(alphabet, remaining - 1, index, values, checked);
        values.pop();
    }
}

#[test]
fn scalable_solver_matches_oracle_on_all_small_sorted_multisets() {
    let alphabet = [-2.0, -1.0, 0.0, 1.0, 2.0];
    let mut checked = 0;
    for length in 4..=10 {
        enumerate_multisets(&alphabet, length, 0, &mut Vec::new(), &mut checked);
    }
    assert_eq!(checked, 2_947);
}

#[test]
fn scalable_solver_matches_oracle_on_100000_deterministic_groups() {
    let palette = [-32.0, -3.0, 0.0, 5.0, 47.0];
    let mut state = 0x5eed_0600_cafe_babe_u64;
    for group_index in 0..100_000 {
        let length = if group_index < 50_000 { 32 } else { 64 };
        let mut values = Vec::with_capacity(length);
        for _ in 0..length {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let index = usize::try_from(state >> 32).unwrap() % palette.len();
            values.push(palette[index]);
        }
        let scalable = fit_optimal_additive_levels(&values).unwrap();
        let oracle = fit_optimal_additive_levels_oracle(&values).unwrap();
        assert_additive_equivalent(&scalable, &oracle);
    }
}

#[test]
fn transformations_duplicates_outliers_and_instrumentation_remain_exact() {
    let fixtures = [
        vec![-8.0, -8.0, -2.0, -2.0, 2.0, 2.0, 8.0, 8.0],
        vec![-6.0, -3.0, 0.0, 0.0, 0.0, 0.0, 3.0, 6.0],
        vec![-2.0, -1.0, -1.0, 0.0, 0.0],
        vec![-4.0, -4.0, -4.0, -4.0, 4.0, 4.0, 4.0, 4.0],
        vec![5.0; 8],
        vec![-1000.0, -1.0, -1.0, 0.0, 0.0, 1.0, 1.0, 100.0],
    ];
    let mut observed_faces = [false; 4];
    let mut exercised_face_search = [false; 4];
    for values in fixtures {
        for transformed in [
            values.clone(),
            values.iter().map(|value| value + 17.0).collect(),
            values.iter().map(|value| value * 3.5).collect(),
        ] {
            let (scalable, instrumentation) =
                fit_optimal_additive_levels_instrumented(&transformed).unwrap();
            let oracle = fit_optimal_additive_levels_oracle(&transformed).unwrap();
            assert_eq!(
                (scalable.face, scalable.boundaries),
                (oracle.face, oracle.boundaries),
                "values={transformed:?}; scalable={scalable:?}; oracle={oracle:?}"
            );
            assert_additive_equivalent(&scalable, &oracle);
            observed_faces[scalable.face as usize] = true;
            assert!(instrumentation.peak_temporary_bytes > 0);
            for (index, counters) in instrumentation.faces.into_iter().enumerate() {
                assert_eq!(
                    counters.arrangement_cells,
                    counters.candidates_solved + counters.candidates_pruned
                );
                assert_eq!(
                    counters.unique_value_count,
                    instrumentation.faces[0].unique_value_count
                );
                assert!(counters.temporary_bytes >= instrumentation.peak_temporary_bytes);
                exercised_face_search[index] |= counters.candidates_solved > 0;
            }
        }
    }
    assert!(observed_faces[AdditiveFitFace::Interior as usize]);
    assert!(observed_faces[AdditiveFitFace::MiddleCoincident as usize]);
    assert!(observed_faces[AdditiveFitFace::AllCoincident as usize]);
    assert_eq!(exercised_face_search, [true; 4]);
}
