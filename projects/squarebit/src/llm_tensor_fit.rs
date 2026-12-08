//! Deterministic scalar four-level fitting and additive-codebook projection.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::mem;

/// Globally optimal ordered four-cluster scalar fit under squared error.
#[derive(Clone, Debug, PartialEq)]
pub struct FourLevelFit {
    pub boundaries: [usize; 3],
    pub counts: [usize; 4],
    pub means: [f64; 4],
    pub squared_error: f64,
    pub energy: f64,
}

/// Weighted projection of four means onto the additive parallelogram.
#[derive(Clone, Debug, PartialEq)]
pub struct AdditiveCodebookProjection {
    pub levels: [f64; 4],
    pub normalized_residual: f64,
    pub fixed_assignment_squared_error: f64,
    pub reassigned_squared_error: f64,
    pub energy: f64,
}

/// Disjoint active-set face containing an optimal additive codebook.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum AdditiveFitFace {
    Interior,
    MiddleCoincident,
    PairedCoincident,
    AllCoincident,
}

/// Globally optimal ordered additive four-level scalar fit.
#[derive(Clone, Debug, PartialEq)]
pub struct OptimalAdditiveFit {
    pub boundaries: [usize; 3],
    pub counts: [usize; 4],
    pub levels: [f64; 4],
    pub midpoint: f64,
    pub outer_offset: f64,
    pub inner_offset: f64,
    pub squared_error: f64,
    pub reassigned_squared_error: f64,
    pub energy: f64,
    pub face: AdditiveFitFace,
}

/// Per-face work counters for the scalable additive fitter.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AdditiveFitFaceInstrumentation {
    pub unique_value_count: usize,
    pub arrangement_cells: u64,
    pub candidates_solved: u64,
    pub candidates_pruned: u64,
    pub temporary_bytes: usize,
}

/// Deterministic work and temporary-storage accounting for one additive fit.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct AdditiveFitInstrumentation {
    pub faces: [AdditiveFitFaceInstrumentation; 4],
    pub peak_temporary_bytes: usize,
}

/// Typed fitting, sampling, or floating-point validation failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LlmTensorFitError {
    TooFewValues { count: usize },
    NonFiniteValue,
    NoGroups,
    InvalidSampleCount,
    CountOverflow,
    PrefixOverflow,
    InvalidIntervalEndpoint,
    SingularSolve,
    ImpossibleCanonicalCuts,
    OracleDisagreement,
    BenchmarkCounterOverflow,
    ArithmeticOverflow,
    OptimizationInvariant,
}

impl fmt::Display for LlmTensorFitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooFewValues { count } => {
                write!(
                    formatter,
                    "four-level fitting needs at least four values; got {count}"
                )
            }
            Self::NonFiniteValue => write!(formatter, "tensor group contains a nonfinite value"),
            Self::NoGroups => write!(formatter, "tensor contains no complete groups"),
            Self::InvalidSampleCount => write!(formatter, "sample count must be positive"),
            Self::CountOverflow => write!(formatter, "compressed multiplicity overflowed"),
            Self::PrefixOverflow => write!(formatter, "compressed prefix arithmetic overflowed"),
            Self::InvalidIntervalEndpoint => {
                write!(
                    formatter,
                    "symmetric threshold interval endpoint is invalid"
                )
            }
            Self::SingularSolve => {
                write!(formatter, "an expected full-rank face solve was singular")
            }
            Self::ImpossibleCanonicalCuts => {
                write!(
                    formatter,
                    "candidate levels imply impossible canonical cuts"
                )
            }
            Self::OracleDisagreement => {
                write!(formatter, "scalable and exhaustive additive fits disagree")
            }
            Self::BenchmarkCounterOverflow => {
                write!(formatter, "additive-fit instrumentation counter overflowed")
            }
            Self::ArithmeticOverflow => write!(formatter, "tensor-fit arithmetic overflowed"),
            Self::OptimizationInvariant => write!(
                formatter,
                "nearest reassignment disagrees with the additive optimum"
            ),
        }
    }
}

/// Finds the global squared-error optimum over ordered additive codebooks.
///
/// The production search compresses equal values without splitting ties and
/// enumerates the symmetric-threshold arrangement in `O(u^2)` cells, where
/// `u` is the number of unique input values. The four disjoint cone faces are
/// searched independently.
///
/// # Errors
///
/// Returns an error for fewer than four values, nonfinite input, failed finite
/// arithmetic, or a material disagreement with nearest-level reassignment.
pub fn fit_optimal_additive_levels(
    values: &[f64],
) -> Result<OptimalAdditiveFit, LlmTensorFitError> {
    fit_optimal_additive_levels_instrumented(values).map(|(fit, _)| fit)
}

/// Runs the production exact additive solver and returns deterministic counters.
///
/// # Errors
///
/// Returns the same typed failures as [`fit_optimal_additive_levels`].
pub fn fit_optimal_additive_levels_instrumented(
    values: &[f64],
) -> Result<(OptimalAdditiveFit, AdditiveFitInstrumentation), LlmTensorFitError> {
    validate_fit_values(values)?;
    let data = UniqueValues::from_values(values)?;
    let mut instrumentation = AdditiveFitInstrumentation::new(&data);
    let mut best = Some(all_coincident_fit(&data)?);
    if let Some(projected) = projected_reassigned_incumbent(&data)? {
        update_best(&mut best, projected, data.centered_energy());
    }

    search_interior(&data, &mut best, &mut instrumentation)?;
    search_middle_coincident(&data, &mut best, &mut instrumentation)?;
    search_paired_coincident(&data, &mut best, &mut instrumentation)?;
    search_all_coincident(&data, &mut best, &mut instrumentation)?;

    let result = best.ok_or(LlmTensorFitError::OptimizationInvariant)?;
    finalize_additive_fit(values, result, data.origin, data.centered_energy())
        .map(|fit| (fit, instrumentation))
}

/// Retains the cubic weak-boundary search as an explicit correctness oracle.
///
/// This diagnostic API never serves as a production fallback.
///
/// # Errors
///
/// Returns the same typed failures as [`fit_optimal_additive_levels`].
pub fn fit_optimal_additive_levels_oracle(
    values: &[f64],
) -> Result<OptimalAdditiveFit, LlmTensorFitError> {
    validate_fit_values(values)?;
    let data = UniqueValues::from_values(values)?;
    let mut best = Some(all_coincident_fit(&data)?);
    for first in 0..=data.len() {
        for second in first..=data.len() {
            for third in second..=data.len() {
                let cuts = [first, second, third];
                let (counts, sums) = data.four_segment_stats(cuts)?;
                for candidate in additive_candidates(counts, sums)?.into_iter().flatten() {
                    if let Some(canonical) = canonical_fit_for_candidate(&data, candidate)? {
                        update_best(&mut best, canonical, data.centered_energy());
                    }
                }
            }
        }
    }
    let result = best.ok_or(LlmTensorFitError::OptimizationInvariant)?;
    finalize_additive_fit(values, result, data.origin, data.centered_energy())
}

#[derive(Clone, Copy)]
struct UniqueBucket {
    value: f64,
    raw_value: f64,
    multiplicity: usize,
    weighted_sum: f64,
    weighted_squared_sum: f64,
}

#[derive(Clone, Copy)]
struct BucketAccumulator {
    value: f64,
    raw_value: f64,
    multiplicity: usize,
    weighted_sum: f64,
    weighted_squared_sum: f64,
}

struct UniqueValues {
    buckets: Vec<UniqueBucket>,
    prefix_counts: Vec<usize>,
    prefix_sums: Vec<f64>,
    prefix_squared_sums: Vec<f64>,
    origin: f64,
    raw_energy: f64,
    temporary_bytes: usize,
}

impl UniqueValues {
    #[allow(clippy::too_many_lines)]
    fn from_values(values: &[f64]) -> Result<Self, LlmTensorFitError> {
        let minimum = values.iter().copied().min_by(f64::total_cmp).ok_or(
            LlmTensorFitError::TooFewValues {
                count: values.len(),
            },
        )?;
        let maximum = values.iter().copied().max_by(f64::total_cmp).ok_or(
            LlmTensorFitError::TooFewValues {
                count: values.len(),
            },
        )?;
        let origin = finite_midpoint(minimum, maximum)?;
        let mut map = BTreeMap::<u64, BucketAccumulator>::new();
        for &raw_value in values {
            let centered = raw_value - origin;
            if !centered.is_finite() {
                return Err(LlmTensorFitError::PrefixOverflow);
            }
            let value = if centered == 0.0 { 0.0 } else { centered };
            let entry = map
                .entry(ordered_f64_key(value))
                .or_insert(BucketAccumulator {
                    value,
                    raw_value,
                    multiplicity: 0,
                    weighted_sum: 0.0,
                    weighted_squared_sum: 0.0,
                });
            entry.multiplicity = entry
                .multiplicity
                .checked_add(1)
                .ok_or(LlmTensorFitError::CountOverflow)?;
            entry.weighted_sum += value;
            entry.weighted_squared_sum += value * value;
            if !entry.weighted_sum.is_finite() || !entry.weighted_squared_sum.is_finite() {
                return Err(LlmTensorFitError::PrefixOverflow);
            }
        }
        let unique_count = map.len();
        let map_bytes = unique_count
            .checked_mul(
                mem::size_of::<(u64, BucketAccumulator)>()
                    .checked_add(8 * mem::size_of::<usize>())
                    .ok_or(LlmTensorFitError::ArithmeticOverflow)?,
            )
            .ok_or(LlmTensorFitError::ArithmeticOverflow)?;
        let mut buckets = Vec::with_capacity(unique_count);
        for accumulator in map.into_values() {
            buckets.push(UniqueBucket {
                value: accumulator.value,
                raw_value: accumulator.raw_value,
                multiplicity: accumulator.multiplicity,
                weighted_sum: accumulator.weighted_sum,
                weighted_squared_sum: accumulator.weighted_squared_sum,
            });
        }
        let mut prefix_counts = Vec::with_capacity(unique_count + 1);
        let mut prefix_sums = Vec::with_capacity(unique_count + 1);
        let mut prefix_squared_sums = Vec::with_capacity(unique_count + 1);
        prefix_counts.push(0);
        prefix_sums.push(0.0);
        prefix_squared_sums.push(0.0);
        let mut raw_energy = 0.0_f64;
        for bucket in &buckets {
            let next_count = prefix_counts
                .last()
                .copied()
                .unwrap_or(0_usize)
                .checked_add(bucket.multiplicity)
                .ok_or(LlmTensorFitError::CountOverflow)?;
            let mut next_sum = prefix_sums.last().copied().unwrap_or(0.0_f64);
            let mut next_squared_sum = prefix_squared_sums.last().copied().unwrap_or(0.0_f64);
            let mut bucket_sum = 0.0_f64;
            let mut bucket_squared_sum = 0.0_f64;
            for _ in 0..bucket.multiplicity {
                next_sum += bucket.value;
                next_squared_sum += bucket.value * bucket.value;
                bucket_sum += bucket.value;
                bucket_squared_sum += bucket.value * bucket.value;
                raw_energy += bucket.raw_value * bucket.raw_value;
            }
            if bucket_sum.to_bits() != bucket.weighted_sum.to_bits()
                || bucket_squared_sum.to_bits() != bucket.weighted_squared_sum.to_bits()
                || !next_sum.is_finite()
                || !next_squared_sum.is_finite()
                || !raw_energy.is_finite()
            {
                return Err(LlmTensorFitError::PrefixOverflow);
            }
            prefix_counts.push(next_count);
            prefix_sums.push(next_sum);
            prefix_squared_sums.push(next_squared_sum);
        }
        let vector_bytes = buckets
            .capacity()
            .checked_mul(mem::size_of::<UniqueBucket>())
            .and_then(|bytes| {
                prefix_counts
                    .capacity()
                    .checked_mul(mem::size_of::<usize>())
                    .and_then(|counts| bytes.checked_add(counts))
            })
            .and_then(|bytes| {
                prefix_sums
                    .capacity()
                    .checked_mul(mem::size_of::<f64>())
                    .and_then(|sums| bytes.checked_add(sums))
            })
            .and_then(|bytes| {
                prefix_squared_sums
                    .capacity()
                    .checked_mul(mem::size_of::<f64>())
                    .and_then(|squares| bytes.checked_add(squares))
            })
            .ok_or(LlmTensorFitError::ArithmeticOverflow)?;
        let temporary_bytes = map_bytes
            .checked_add(vector_bytes)
            .ok_or(LlmTensorFitError::ArithmeticOverflow)?;
        Ok(Self {
            buckets,
            prefix_counts,
            prefix_sums,
            prefix_squared_sums,
            origin,
            raw_energy,
            temporary_bytes,
        })
    }

    fn len(&self) -> usize {
        self.buckets.len()
    }

    fn total_count(&self) -> usize {
        self.prefix_counts.last().copied().unwrap_or(0)
    }

    fn centered_energy(&self) -> f64 {
        self.prefix_squared_sums.last().copied().unwrap_or(0.0)
    }

    fn raw_energy(&self) -> f64 {
        self.raw_energy
    }

    fn value(&self, index: usize) -> f64 {
        self.buckets[index].value
    }

    fn item_boundary(&self, cut: usize) -> Result<usize, LlmTensorFitError> {
        self.prefix_counts
            .get(cut)
            .copied()
            .ok_or(LlmTensorFitError::ImpossibleCanonicalCuts)
    }

    fn segment_count(&self, start: usize, end: usize) -> Result<usize, LlmTensorFitError> {
        self.item_boundary(end)?
            .checked_sub(self.item_boundary(start)?)
            .ok_or(LlmTensorFitError::ImpossibleCanonicalCuts)
    }

    fn segment_sum(&self, start: usize, end: usize) -> Result<f64, LlmTensorFitError> {
        let sum = self
            .prefix_sums
            .get(end)
            .zip(self.prefix_sums.get(start))
            .map(|(right, left)| right - left)
            .ok_or(LlmTensorFitError::ImpossibleCanonicalCuts)?;
        ensure_finite(&[sum]).map_err(|_| LlmTensorFitError::PrefixOverflow)?;
        Ok(sum)
    }

    fn segment_squared_sum(&self, start: usize, end: usize) -> Result<f64, LlmTensorFitError> {
        let sum = self
            .prefix_squared_sums
            .get(end)
            .zip(self.prefix_squared_sums.get(start))
            .map(|(right, left)| right - left)
            .ok_or(LlmTensorFitError::ImpossibleCanonicalCuts)?;
        ensure_finite(&[sum]).map_err(|_| LlmTensorFitError::PrefixOverflow)?;
        Ok(sum)
    }

    fn four_segment_stats(
        &self,
        cuts: [usize; 3],
    ) -> Result<([usize; 4], [f64; 4]), LlmTensorFitError> {
        if cuts[0] > cuts[1] || cuts[1] > cuts[2] || cuts[2] > self.len() {
            return Err(LlmTensorFitError::ImpossibleCanonicalCuts);
        }
        let ranges = partition_ranges(self.len(), cuts);
        let mut counts = [0_usize; 4];
        let mut sums = [0.0_f64; 4];
        for (position, (start, end)) in ranges.into_iter().enumerate() {
            counts[position] = self.segment_count(start, end)?;
            sums[position] = self.segment_sum(start, end)?;
        }
        Ok((counts, sums))
    }
}

impl AdditiveFitInstrumentation {
    fn new(data: &UniqueValues) -> Self {
        let mut instrumentation = Self {
            faces: [AdditiveFitFaceInstrumentation::default(); 4],
            peak_temporary_bytes: data.temporary_bytes,
        };
        for face in &mut instrumentation.faces {
            face.unique_value_count = data.len();
            face.temporary_bytes = data.temporary_bytes;
        }
        instrumentation
    }

    fn record_cell(
        &mut self,
        face: AdditiveFitFace,
        pruned: bool,
    ) -> Result<(), LlmTensorFitError> {
        let counters = &mut self.faces[face_index(face)];
        counters.arrangement_cells = counters
            .arrangement_cells
            .checked_add(1)
            .ok_or(LlmTensorFitError::BenchmarkCounterOverflow)?;
        let counter = if pruned {
            &mut counters.candidates_pruned
        } else {
            &mut counters.candidates_solved
        };
        *counter = counter
            .checked_add(1)
            .ok_or(LlmTensorFitError::BenchmarkCounterOverflow)?;
        Ok(())
    }
}

fn validate_fit_values(values: &[f64]) -> Result<(), LlmTensorFitError> {
    if values.len() < 4 {
        return Err(LlmTensorFitError::TooFewValues {
            count: values.len(),
        });
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(LlmTensorFitError::NonFiniteValue);
    }
    Ok(())
}

fn ordered_f64_key(value: f64) -> u64 {
    let bits = value.to_bits();
    if bits >> 63 == 0 {
        bits ^ (1_u64 << 63)
    } else {
        !bits
    }
}

#[derive(Clone, Copy)]
struct AdditiveCandidate {
    levels: [f64; 4],
    midpoint: f64,
    outer_offset: f64,
    inner_offset: f64,
    face: AdditiveFitFace,
}

fn additive_candidates(
    counts: [usize; 4],
    sums: [f64; 4],
) -> Result<[Option<AdditiveCandidate>; 4], LlmTensorFitError> {
    let n = [
        count_as_f64(counts[0])?,
        count_as_f64(counts[1])?,
        count_as_f64(counts[2])?,
        count_as_f64(counts[3])?,
    ];
    let total_count = n.iter().sum::<f64>();
    let total_sum = sums.iter().sum::<f64>();
    let outer_delta_count = -n[0] + n[3];
    let inner_delta_count = -n[1] + n[2];
    let outer_count = n[0] + n[3];
    let inner_count = n[1] + n[2];
    let outer_delta_sum = -sums[0] + sums[3];
    let inner_delta_sum = -sums[1] + sums[2];

    let interior_matrix = [
        [total_count, outer_delta_count, inner_delta_count],
        [outer_delta_count, outer_count, 0.0],
        [inner_delta_count, 0.0, inner_count],
    ];
    let interior = solve3_checked(
        interior_matrix,
        [total_sum, outer_delta_sum, inner_delta_sum],
    )?
    .filter(|solution| {
        let tolerance = offset_tolerance(solution[1], solution[2]);
        solution[1] - solution[2] > tolerance && solution[2] > tolerance
    })
    .map(|solution| {
        candidate(
            solution[0],
            solution[1],
            solution[2],
            AdditiveFitFace::Interior,
        )
    });

    let middle_matrix = [
        [total_count, outer_delta_count],
        [outer_delta_count, outer_count],
    ];
    let middle = solve2_checked(middle_matrix, [total_sum, outer_delta_sum])?
        .filter(|solution| solution[1] > offset_tolerance(solution[1], 0.0))
        .map(|solution| {
            candidate(
                solution[0],
                solution[1],
                0.0,
                AdditiveFitFace::MiddleCoincident,
            )
        });

    let paired_delta_count = -n[0] - n[1] + n[2] + n[3];
    let paired_delta_sum = -sums[0] - sums[1] + sums[2] + sums[3];
    let paired_matrix = [
        [total_count, paired_delta_count],
        [paired_delta_count, total_count],
    ];
    let paired = solve2_checked(paired_matrix, [total_sum, paired_delta_sum])?
        .filter(|solution| solution[1] > offset_tolerance(solution[1], solution[1]))
        .map(|solution| {
            candidate(
                solution[0],
                solution[1],
                solution[1],
                AdditiveFitFace::PairedCoincident,
            )
        });

    let vertex = Some(candidate(
        total_sum / total_count,
        0.0,
        0.0,
        AdditiveFitFace::AllCoincident,
    ));
    Ok([interior, middle, paired, vertex])
}

fn candidate(midpoint: f64, outer: f64, inner: f64, face: AdditiveFitFace) -> AdditiveCandidate {
    AdditiveCandidate {
        levels: [
            midpoint - outer,
            midpoint - inner,
            midpoint + inner,
            midpoint + outer,
        ],
        midpoint,
        outer_offset: outer,
        inner_offset: inner,
        face,
    }
}

fn offset_tolerance(outer: f64, inner: f64) -> f64 {
    f64::EPSILON * 1024.0 * outer.abs().max(inner.abs()).max(f64::MIN_POSITIVE)
}

fn face_index(face: AdditiveFitFace) -> usize {
    match face {
        AdditiveFitFace::Interior => 0,
        AdditiveFitFace::MiddleCoincident => 1,
        AdditiveFitFace::PairedCoincident => 2,
        AdditiveFitFace::AllCoincident => 3,
    }
}

fn additive_candidate_for_face(
    counts: [usize; 4],
    sums: [f64; 4],
    face: AdditiveFitFace,
) -> Result<Option<AdditiveCandidate>, LlmTensorFitError> {
    Ok(additive_candidates(counts, sums)?[face_index(face)])
}

fn search_interior(
    data: &UniqueValues,
    best: &mut Option<OptimalAdditiveFit>,
    instrumentation: &mut AdditiveFitInstrumentation,
) -> Result<(), LlmTensorFitError> {
    let unique_count = data.len();
    let line_count = unique_count
        .checked_mul(3)
        .ok_or(LlmTensorFitError::ArithmeticOverflow)?;
    let arrangement_bound = line_count
        .checked_mul(
            line_count
                .checked_add(1)
                .ok_or(LlmTensorFitError::ArithmeticOverflow)?,
        )
        .and_then(|product| product.checked_div(2))
        .and_then(|cells| cells.checked_add(1))
        .ok_or(LlmTensorFitError::ArithmeticOverflow)?;

    for first in 0..=unique_count {
        let mut first_middle = 0_usize;
        let mut last_middle = 0_usize;
        for third in first..=unique_count {
            let lower_midpoint = if first == 0 {
                f64::NEG_INFINITY
            } else {
                finite_midpoint(data.value(first - 1), data.value(third - 1))?
            };
            let upper_midpoint = if third == unique_count {
                f64::INFINITY
            } else {
                finite_midpoint(data.value(first), data.value(third))?
            };
            while first_middle < unique_count && data.value(first_middle) <= lower_midpoint {
                first_middle += 1;
            }
            while last_middle < unique_count && data.value(last_middle) < upper_midpoint {
                last_middle += 1;
            }
            let start = first_middle.max(first);
            let end = last_middle.min(third);
            if start > end {
                continue;
            }
            for second in start..=end {
                if usize::try_from(
                    instrumentation.faces[face_index(AdditiveFitFace::Interior)].arrangement_cells,
                )
                .map_err(|_| LlmTensorFitError::BenchmarkCounterOverflow)?
                    >= arrangement_bound
                {
                    return Err(LlmTensorFitError::OptimizationInvariant);
                }
                let cuts = [first, second, third];
                if should_prune(data, cuts, best.as_ref())? {
                    instrumentation.record_cell(AdditiveFitFace::Interior, true)?;
                    continue;
                }
                instrumentation.record_cell(AdditiveFitFace::Interior, false)?;
                let (counts, sums) = data.four_segment_stats(cuts)?;
                if let Some(candidate) =
                    additive_candidate_for_face(counts, sums, AdditiveFitFace::Interior)?
                {
                    if let Some(fit) = fit_for_cuts(data, candidate, cuts)? {
                        update_best(best, fit, data.centered_energy());
                    }
                }
            }
        }
    }
    Ok(())
}

fn search_middle_coincident(
    data: &UniqueValues,
    best: &mut Option<OptimalAdditiveFit>,
    instrumentation: &mut AdditiveFitInstrumentation,
) -> Result<(), LlmTensorFitError> {
    for left in 0..=data.len() {
        for right in left..=data.len() {
            let cuts = [left, right, right];
            if should_prune(data, cuts, best.as_ref())? {
                instrumentation.record_cell(AdditiveFitFace::MiddleCoincident, true)?;
                continue;
            }
            instrumentation.record_cell(AdditiveFitFace::MiddleCoincident, false)?;
            let (counts, sums) = data.four_segment_stats(cuts)?;
            if let Some(candidate) =
                additive_candidate_for_face(counts, sums, AdditiveFitFace::MiddleCoincident)?
            {
                if let Some(fit) = fit_for_cuts(data, candidate, cuts)? {
                    update_best(best, fit, data.centered_energy());
                }
            }
        }
    }
    Ok(())
}

fn search_paired_coincident(
    data: &UniqueValues,
    best: &mut Option<OptimalAdditiveFit>,
    instrumentation: &mut AdditiveFitInstrumentation,
) -> Result<(), LlmTensorFitError> {
    for cut in 0..=data.len() {
        let cuts = [cut, cut, data.len()];
        if should_prune(data, cuts, best.as_ref())? {
            instrumentation.record_cell(AdditiveFitFace::PairedCoincident, true)?;
            continue;
        }
        instrumentation.record_cell(AdditiveFitFace::PairedCoincident, false)?;
        let (counts, sums) = data.four_segment_stats(cuts)?;
        if let Some(candidate) =
            additive_candidate_for_face(counts, sums, AdditiveFitFace::PairedCoincident)?
        {
            if let Some(fit) = fit_for_cuts(data, candidate, cuts)? {
                update_best(best, fit, data.centered_energy());
            }
        }
    }
    Ok(())
}

fn search_all_coincident(
    data: &UniqueValues,
    best: &mut Option<OptimalAdditiveFit>,
    instrumentation: &mut AdditiveFitInstrumentation,
) -> Result<(), LlmTensorFitError> {
    instrumentation.record_cell(AdditiveFitFace::AllCoincident, false)?;
    update_best(best, all_coincident_fit(data)?, data.centered_energy());
    Ok(())
}

fn should_prune(
    data: &UniqueValues,
    cuts: [usize; 3],
    incumbent: Option<&OptimalAdditiveFit>,
) -> Result<bool, LlmTensorFitError> {
    let Some(incumbent) = incumbent else {
        return Ok(false);
    };
    let raw_lower_bound = unconstrained_partition_error(data, cuts)?;
    let rounding_allowance = f64::EPSILON
        * 4096.0
        * data
            .centered_energy()
            .abs()
            .max(raw_lower_bound.abs())
            .max(f64::MIN_POSITIVE);
    let conservative_lower_bound = (raw_lower_bound - rounding_allowance).max(0.0);
    Ok(conservative_lower_bound > incumbent.squared_error)
}

fn unconstrained_partition_error(
    data: &UniqueValues,
    cuts: [usize; 3],
) -> Result<f64, LlmTensorFitError> {
    let mut error = 0.0_f64;
    for (start, end) in partition_ranges(data.len(), cuts) {
        if start == end {
            continue;
        }
        let count = count_as_f64(data.segment_count(start, end)?)?;
        let sum = data.segment_sum(start, end)?;
        let squared_sum = data.segment_squared_sum(start, end)?;
        error += (squared_sum - sum * sum / count).max(0.0);
    }
    ensure_finite(&[error])?;
    Ok(error)
}

fn all_coincident_fit(data: &UniqueValues) -> Result<OptimalAdditiveFit, LlmTensorFitError> {
    let total_count = count_as_f64(data.total_count())?;
    let total_sum = data.segment_sum(0, data.len())?;
    let candidate = candidate(
        total_sum / total_count,
        0.0,
        0.0,
        AdditiveFitFace::AllCoincident,
    );
    fit_for_cuts(data, candidate, [data.len(), data.len(), data.len()])?
        .ok_or(LlmTensorFitError::OptimizationInvariant)
}

fn projected_reassigned_incumbent(
    data: &UniqueValues,
) -> Result<Option<OptimalAdditiveFit>, LlmTensorFitError> {
    let Some(weighted_fit) = weighted_unrestricted_four_level_fit(data)? else {
        return Ok(None);
    };
    let counts = weighted_fit.counts;
    let means = weighted_fit.means;
    let signs = [1.0_f64, -1.0, -1.0, 1.0];
    let residual = means[0] + means[3] - means[1] - means[2];
    let mut weights = [0.0_f64; 4];
    for (position, count) in counts.into_iter().enumerate() {
        weights[position] = count_as_f64(count)?;
    }
    let denominator = weights.iter().map(|weight| weight.recip()).sum::<f64>();
    let multiplier = residual / denominator;
    let projected: [f64; 4] = std::array::from_fn(|position| {
        means[position] - multiplier * signs[position] / weights[position]
    });
    ensure_finite(&projected)?;
    if projected.windows(2).any(|pair| pair[0] > pair[1]) {
        return Ok(None);
    }
    let midpoint = finite_midpoint(projected[0], projected[3])?;
    let outer_offset = projected[3] * 0.5 - projected[0] * 0.5;
    let inner_offset = projected[2] * 0.5 - projected[1] * 0.5;
    if !outer_offset.is_finite()
        || !inner_offset.is_finite()
        || outer_offset < inner_offset
        || inner_offset < 0.0
    {
        return Ok(None);
    }
    let tolerance = offset_tolerance(outer_offset, inner_offset);
    let projected_candidate = if outer_offset <= tolerance {
        candidate(midpoint, 0.0, 0.0, AdditiveFitFace::AllCoincident)
    } else if inner_offset <= tolerance {
        candidate(
            midpoint,
            outer_offset,
            0.0,
            AdditiveFitFace::MiddleCoincident,
        )
    } else if outer_offset - inner_offset <= tolerance {
        let paired_offset = finite_midpoint(inner_offset, outer_offset)?;
        candidate(
            midpoint,
            paired_offset,
            paired_offset,
            AdditiveFitFace::PairedCoincident,
        )
    } else {
        candidate(
            midpoint,
            outer_offset,
            inner_offset,
            AdditiveFitFace::Interior,
        )
    };
    canonical_fit_for_candidate(data, projected_candidate)
}

#[derive(Clone, Copy)]
struct WeightedDpState {
    error: f64,
    boundaries: [usize; 3],
}

struct WeightedFourLevelFit {
    counts: [usize; 4],
    means: [f64; 4],
}

fn weighted_unrestricted_four_level_fit(
    data: &UniqueValues,
) -> Result<Option<WeightedFourLevelFit>, LlmTensorFitError> {
    if data.len() < 4 {
        return Ok(None);
    }
    let mut previous = vec![None::<WeightedDpState>; data.len() + 1];
    for (end, state) in previous.iter_mut().enumerate().skip(1) {
        *state = Some(WeightedDpState {
            error: segment_cluster_error(data, 0, end)?,
            boundaries: [0; 3],
        });
    }
    for cluster_count in 2..=4 {
        let mut current = vec![None::<WeightedDpState>; data.len() + 1];
        for (end, state) in current.iter_mut().enumerate().skip(cluster_count) {
            for (start, prefix) in previous
                .iter()
                .copied()
                .enumerate()
                .take(end)
                .skip(cluster_count - 1)
            {
                let Some(prefix) = prefix else {
                    continue;
                };
                let mut boundaries = prefix.boundaries;
                boundaries[cluster_count - 2] = start;
                let error = prefix.error + segment_cluster_error(data, start, end)?;
                let proposal = WeightedDpState { error, boundaries };
                if state.is_none_or(|current_state| dp_state_is_better(proposal, current_state)) {
                    *state = Some(proposal);
                }
            }
        }
        previous = current;
    }
    let state = previous[data.len()].ok_or(LlmTensorFitError::OptimizationInvariant)?;
    let (counts, sums) = data.four_segment_stats(state.boundaries)?;
    let mut means = [0.0_f64; 4];
    for position in 0..4 {
        means[position] = sums[position] / count_as_f64(counts[position])?;
    }
    Ok(Some(WeightedFourLevelFit { counts, means }))
}

fn segment_cluster_error(
    data: &UniqueValues,
    start: usize,
    end: usize,
) -> Result<f64, LlmTensorFitError> {
    let count = count_as_f64(data.segment_count(start, end)?)?;
    let sum = data.segment_sum(start, end)?;
    let squared_sum = data.segment_squared_sum(start, end)?;
    let error = (squared_sum - sum * sum / count).max(0.0);
    ensure_finite(&[error])?;
    Ok(error)
}

fn dp_state_is_better(proposal: WeightedDpState, current: WeightedDpState) -> bool {
    proposal.error.total_cmp(&current.error).is_lt()
        || (proposal.error.total_cmp(&current.error).is_eq()
            && proposal.boundaries < current.boundaries)
}

fn canonical_fit_for_candidate(
    data: &UniqueValues,
    candidate: AdditiveCandidate,
) -> Result<Option<OptimalAdditiveFit>, LlmTensorFitError> {
    let cuts = canonical_cuts(data, candidate)?;
    fit_for_cuts(data, candidate, cuts)
}

fn canonical_cuts(
    data: &UniqueValues,
    candidate: AdditiveCandidate,
) -> Result<[usize; 3], LlmTensorFitError> {
    match candidate.face {
        AdditiveFitFace::Interior => {
            let left = level_midpoint(candidate.levels[0], candidate.levels[1])?;
            let middle = level_midpoint(candidate.levels[1], candidate.levels[2])?;
            let right = level_midpoint(candidate.levels[2], candidate.levels[3])?;
            Ok([
                cut_for_threshold(data, left),
                cut_for_threshold(data, middle),
                cut_for_threshold(data, right),
            ])
        }
        AdditiveFitFace::MiddleCoincident => {
            let left = level_midpoint(candidate.levels[0], candidate.levels[1])?;
            let right = level_midpoint(candidate.levels[2], candidate.levels[3])?;
            let left_cut = cut_for_threshold(data, left);
            let right_cut = cut_for_threshold(data, right);
            Ok([left_cut, right_cut, right_cut])
        }
        AdditiveFitFace::PairedCoincident => {
            let threshold = level_midpoint(candidate.levels[1], candidate.levels[2])?;
            let cut = cut_for_threshold(data, threshold);
            Ok([cut, cut, data.len()])
        }
        AdditiveFitFace::AllCoincident => Ok([data.len(), data.len(), data.len()]),
    }
}

fn cut_for_threshold(data: &UniqueValues, threshold: f64) -> usize {
    data.buckets
        .partition_point(|bucket| bucket.value <= threshold)
}

fn fit_for_cuts(
    data: &UniqueValues,
    candidate: AdditiveCandidate,
    cuts: [usize; 3],
) -> Result<Option<OptimalAdditiveFit>, LlmTensorFitError> {
    if !candidate.levels.iter().all(|level| level.is_finite()) {
        return Err(LlmTensorFitError::ArithmeticOverflow);
    }
    if canonical_cuts(data, candidate)? != cuts {
        return Ok(None);
    }
    let (counts, sums) = data.four_segment_stats(cuts)?;
    let squared_error = additive_error(counts, sums, data.centered_energy(), candidate.levels)?;
    let boundaries = [
        data.item_boundary(cuts[0])?,
        data.item_boundary(cuts[1])?,
        data.item_boundary(cuts[2])?,
    ];
    Ok(Some(OptimalAdditiveFit {
        boundaries,
        counts,
        levels: candidate.levels,
        midpoint: candidate.midpoint,
        outer_offset: candidate.outer_offset,
        inner_offset: candidate.inner_offset,
        squared_error,
        reassigned_squared_error: squared_error,
        energy: data.raw_energy(),
        face: candidate.face,
    }))
}

fn update_best(
    best: &mut Option<OptimalAdditiveFit>,
    proposal: OptimalAdditiveFit,
    centered_energy: f64,
) {
    if best
        .as_ref()
        .is_none_or(|current| additive_fit_is_better(&proposal, current, centered_energy))
    {
        *best = Some(proposal);
    }
}

fn additive_fit_is_better(
    proposal: &OptimalAdditiveFit,
    current: &OptimalAdditiveFit,
    centered_energy: f64,
) -> bool {
    let tolerance = error_tolerance(
        proposal.squared_error,
        current.squared_error,
        centered_energy,
    );
    proposal.squared_error + tolerance < current.squared_error
        || ((proposal.squared_error - current.squared_error).abs() <= tolerance
            && (proposal.boundaries < current.boundaries
                || (proposal.boundaries == current.boundaries && proposal.face < current.face)))
}

fn finalize_additive_fit(
    values: &[f64],
    mut result: OptimalAdditiveFit,
    origin: f64,
    centered_energy: f64,
) -> Result<OptimalAdditiveFit, LlmTensorFitError> {
    for level in &mut result.levels {
        *level += origin;
    }
    result.midpoint += origin;
    if !result.levels.iter().all(|level| level.is_finite()) || !result.midpoint.is_finite() {
        return Err(LlmTensorFitError::ArithmeticOverflow);
    }
    let reassigned = nearest_level_error(values, result.levels)?;
    let tolerance = error_tolerance(result.squared_error, reassigned, centered_energy);
    if (reassigned - result.squared_error).abs() > tolerance {
        return Err(LlmTensorFitError::OptimizationInvariant);
    }
    if result
        .counts
        .iter()
        .try_fold(0_usize, |total, count| total.checked_add(*count))
        != Some(values.len())
    {
        return Err(LlmTensorFitError::ImpossibleCanonicalCuts);
    }
    result.reassigned_squared_error = reassigned;
    Ok(result)
}

fn finite_midpoint(left: f64, right: f64) -> Result<f64, LlmTensorFitError> {
    if !left.is_finite() || !right.is_finite() || left > right {
        return Err(LlmTensorFitError::InvalidIntervalEndpoint);
    }
    let difference = right - left;
    let midpoint = if difference.is_finite() {
        left + difference * 0.5
    } else {
        left * 0.5 + right * 0.5
    };
    midpoint
        .is_finite()
        .then_some(midpoint)
        .ok_or(LlmTensorFitError::InvalidIntervalEndpoint)
}

fn level_midpoint(left: f64, right: f64) -> Result<f64, LlmTensorFitError> {
    finite_midpoint(left, right)
}

fn additive_error(
    counts: [usize; 4],
    sums: [f64; 4],
    square_sum: f64,
    levels: [f64; 4],
) -> Result<f64, LlmTensorFitError> {
    let mut error = square_sum;
    for position in 0..4 {
        let count = count_as_f64(counts[position])?;
        error +=
            levels[position] * levels[position] * count - 2.0 * levels[position] * sums[position];
    }
    ensure_finite(&[error])?;
    let tolerance = f64::EPSILON * 512.0 * square_sum.abs().max(f64::MIN_POSITIVE);
    if error < -tolerance {
        return Err(LlmTensorFitError::ArithmeticOverflow);
    }
    Ok(error.max(0.0))
}

fn nearest_level_error(values: &[f64], levels: [f64; 4]) -> Result<f64, LlmTensorFitError> {
    let error = values
        .iter()
        .map(|value| {
            levels
                .iter()
                .map(|level| (value - level).powi(2))
                .min_by(f64::total_cmp)
                .unwrap_or(f64::INFINITY)
        })
        .sum::<f64>();
    ensure_finite(&[error])?;
    Ok(error)
}

fn error_tolerance(left: f64, right: f64, energy: f64) -> f64 {
    f64::EPSILON
        * 4096.0
        * left
            .abs()
            .max(right.abs())
            .max(energy.abs())
            .max(f64::MIN_POSITIVE)
}

fn solve2_checked(
    matrix: [[f64; 2]; 2],
    rhs: [f64; 2],
) -> Result<Option<[f64; 2]>, LlmTensorFitError> {
    let determinant = matrix[0][0] * matrix[1][1] - matrix[0][1] * matrix[1][0];
    ensure_finite(&[determinant])?;
    let solution = solve2(matrix, rhs);
    if !determinant.total_cmp(&0.0).is_eq() && solution.is_none() {
        return Err(LlmTensorFitError::SingularSolve);
    }
    Ok(solution)
}

fn solve3_checked(
    matrix: [[f64; 3]; 3],
    rhs: [f64; 3],
) -> Result<Option<[f64; 3]>, LlmTensorFitError> {
    let determinant = matrix[0][0] * (matrix[1][1] * matrix[2][2] - matrix[1][2] * matrix[2][1])
        - matrix[0][1] * (matrix[1][0] * matrix[2][2] - matrix[1][2] * matrix[2][0])
        + matrix[0][2] * (matrix[1][0] * matrix[2][1] - matrix[1][1] * matrix[2][0]);
    ensure_finite(&[determinant])?;
    let solution = solve3(matrix, rhs);
    if !determinant.total_cmp(&0.0).is_eq() && solution.is_none() {
        return Err(LlmTensorFitError::SingularSolve);
    }
    Ok(solution)
}

fn solve2(mut matrix: [[f64; 2]; 2], mut rhs: [f64; 2]) -> Option<[f64; 2]> {
    if matrix[1][0].abs() > matrix[0][0].abs() {
        matrix.swap(0, 1);
        rhs.swap(0, 1);
    }
    if matrix[0][0] == 0.0 {
        return None;
    }
    let factor = matrix[1][0] / matrix[0][0];
    matrix[1][1] -= factor * matrix[0][1];
    rhs[1] -= factor * rhs[0];
    if matrix[1][1] == 0.0 {
        return None;
    }
    let second = rhs[1] / matrix[1][1];
    let first = (rhs[0] - matrix[0][1] * second) / matrix[0][0];
    [first, second]
        .into_iter()
        .all(f64::is_finite)
        .then_some([first, second])
}

fn solve3(mut matrix: [[f64; 3]; 3], mut rhs: [f64; 3]) -> Option<[f64; 3]> {
    for pivot in 0..3 {
        let best = (pivot..3).max_by(|left, right| {
            matrix[*left][pivot]
                .abs()
                .total_cmp(&matrix[*right][pivot].abs())
        })?;
        if matrix[best][pivot] == 0.0 {
            return None;
        }
        matrix.swap(pivot, best);
        rhs.swap(pivot, best);
        let pivot_row = matrix[pivot];
        for row in pivot + 1..3 {
            let factor = matrix[row][pivot] / matrix[pivot][pivot];
            for (entry, pivot_entry) in matrix[row][pivot..].iter_mut().zip(&pivot_row[pivot..]) {
                *entry -= factor * pivot_entry;
            }
            rhs[row] -= factor * rhs[pivot];
        }
    }
    let mut solution = [0.0_f64; 3];
    for row in (0..3).rev() {
        let tail = (row + 1..3)
            .map(|column| matrix[row][column] * solution[column])
            .sum::<f64>();
        solution[row] = (rhs[row] - tail) / matrix[row][row];
    }
    solution
        .iter()
        .copied()
        .all(f64::is_finite)
        .then_some(solution)
}

impl Error for LlmTensorFitError {}

/// Fits the global optimum over four nonempty contiguous clusters in sorted 1-D.
///
/// # Errors
///
/// Returns an error for fewer than four values, nonfinite input, or nonfinite
/// accumulated arithmetic.
pub fn fit_four_levels(values: &[f64]) -> Result<FourLevelFit, LlmTensorFitError> {
    validate_fit_values(values)?;
    let (sorted, origin, raw_energy) = centered_sorted_values(values)?;
    let (prefix, squared_prefix) = prefix_sums(&sorted)?;
    let mut previous = vec![None::<WeightedDpState>; sorted.len() + 1];
    for (end, state) in previous.iter_mut().enumerate().skip(1) {
        *state = Some(WeightedDpState {
            error: item_segment_error(&prefix, &squared_prefix, 0, end)?,
            boundaries: [0; 3],
        });
    }
    for cluster_count in 2..=4 {
        let mut current = vec![None::<WeightedDpState>; sorted.len() + 1];
        for (end, state) in current.iter_mut().enumerate().skip(cluster_count) {
            for (start, prefix_state) in previous
                .iter()
                .copied()
                .enumerate()
                .take(end)
                .skip(cluster_count - 1)
            {
                let Some(prefix_state) = prefix_state else {
                    continue;
                };
                let mut boundaries = prefix_state.boundaries;
                boundaries[cluster_count - 2] = start;
                let proposal = WeightedDpState {
                    error: prefix_state.error
                        + item_segment_error(&prefix, &squared_prefix, start, end)?,
                    boundaries,
                };
                if state.is_none_or(|current_state| dp_state_is_better(proposal, current_state)) {
                    *state = Some(proposal);
                }
            }
        }
        previous = current;
    }
    let state = previous[sorted.len()].ok_or(LlmTensorFitError::OptimizationInvariant)?;
    build_four_level_fit(
        &sorted,
        &prefix,
        state.boundaries,
        state.error,
        origin,
        raw_energy,
    )
}

/// Retains the original cubic unrestricted four-level fitter as an oracle.
///
/// # Errors
///
/// Returns an error for fewer than four values, nonfinite input, or nonfinite
/// accumulated arithmetic.
pub fn fit_four_levels_oracle(values: &[f64]) -> Result<FourLevelFit, LlmTensorFitError> {
    validate_fit_values(values)?;
    let (sorted, origin, raw_energy) = centered_sorted_values(values)?;
    let (prefix, squared_prefix) = prefix_sums(&sorted)?;
    let mut best = None::<([usize; 3], f64)>;
    for first in 1..=sorted.len() - 3 {
        for second in first + 1..=sorted.len() - 2 {
            for third in second + 1..sorted.len() {
                let boundaries = [first, second, third];
                let squared_error = partition_error(&prefix, &squared_prefix, boundaries)?;
                if best
                    .as_ref()
                    .is_none_or(|(_, error)| squared_error < *error)
                {
                    best = Some((boundaries, squared_error));
                }
            }
        }
    }
    let (boundaries, squared_error) = best.ok_or(LlmTensorFitError::ArithmeticOverflow)?;
    build_four_level_fit(
        &sorted,
        &prefix,
        boundaries,
        squared_error,
        origin,
        raw_energy,
    )
}

fn centered_sorted_values(values: &[f64]) -> Result<(Vec<f64>, f64, f64), LlmTensorFitError> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let origin = finite_midpoint(sorted[0], sorted[sorted.len() - 1])?;
    let mut raw_energy = 0.0_f64;
    for value in &mut sorted {
        raw_energy += *value * *value;
        *value -= origin;
        if !raw_energy.is_finite() || !value.is_finite() {
            return Err(LlmTensorFitError::PrefixOverflow);
        }
    }
    Ok((sorted, origin, raw_energy))
}

fn item_segment_error(
    prefix: &[f64],
    squared_prefix: &[f64],
    start: usize,
    end: usize,
) -> Result<f64, LlmTensorFitError> {
    let sum = segment_sum(prefix, start, end);
    let square_sum = segment_sum(squared_prefix, start, end);
    let error = (square_sum - sum * sum / count_as_f64(end - start)?).max(0.0);
    ensure_finite(&[error])?;
    Ok(error)
}

fn build_four_level_fit(
    sorted: &[f64],
    prefix: &[f64],
    boundaries: [usize; 3],
    squared_error: f64,
    origin: f64,
    raw_energy: f64,
) -> Result<FourLevelFit, LlmTensorFitError> {
    let ranges = partition_ranges(sorted.len(), boundaries);
    let counts = ranges.map(|(start, end)| end - start);
    let mut means = [0.0_f64; 4];
    for (position, (start, end)) in ranges.into_iter().enumerate() {
        means[position] = segment_sum(prefix, start, end) / count_as_f64(end - start)? + origin;
    }
    let energy = raw_energy;
    ensure_finite(&[squared_error, energy, *means.first().unwrap_or(&0.0)])?;
    Ok(FourLevelFit {
        boundaries,
        counts,
        means,
        squared_error,
        energy,
    })
}

/// Projects fitted means onto `c00 + c11 == c10 + c01` and evaluates error.
///
/// # Errors
///
/// Returns an error for nonfinite inputs or derived arithmetic.
pub fn project_additive_codebook(
    values: &[f64],
    fit: &FourLevelFit,
) -> Result<AdditiveCodebookProjection, LlmTensorFitError> {
    if values.iter().any(|value| !value.is_finite()) {
        return Err(LlmTensorFitError::NonFiniteValue);
    }
    let signs = [1.0_f64, -1.0, -1.0, 1.0];
    let residual = (fit.means[0] - fit.means[1]) + (fit.means[3] - fit.means[2]);
    let mut count_weights = [0.0_f64; 4];
    for (position, &count) in fit.counts.iter().enumerate() {
        count_weights[position] = count_as_f64(count)?;
    }
    let denominator = count_weights.iter().map(|count| 1.0 / count).sum::<f64>();
    let multiplier = residual / denominator;
    let levels = std::array::from_fn(|position| {
        fit.means[position] - multiplier * signs[position] / count_weights[position]
    });
    let projection_cost = (0..4)
        .map(|position| {
            let delta = levels[position] - fit.means[position];
            count_weights[position] * delta * delta
        })
        .sum::<f64>();
    let fixed_assignment_squared_error = fit.squared_error + projection_cost;
    let reassigned_squared_error = values
        .iter()
        .map(|value| {
            levels
                .iter()
                .map(|level| (value - level).powi(2))
                .min_by(f64::total_cmp)
                .unwrap_or(f64::INFINITY)
        })
        .sum::<f64>();
    let range = (fit.means[3] - fit.means[0]).max(f64::MIN_POSITIVE);
    let normalized_residual = residual.abs() / range;
    ensure_finite(&[
        normalized_residual,
        fixed_assignment_squared_error,
        reassigned_squared_error,
        fit.energy,
    ])?;
    Ok(AdditiveCodebookProjection {
        levels,
        normalized_residual,
        fixed_assignment_squared_error,
        reassigned_squared_error,
        energy: fit.energy,
    })
}

/// Selects evenly stratified unique group ordinals including both endpoints.
///
/// # Errors
///
/// Returns an error for zero groups, zero requested samples, or index arithmetic
/// overflow.
pub fn stratified_ordinals(
    total_groups: usize,
    requested: usize,
) -> Result<Vec<usize>, LlmTensorFitError> {
    if total_groups == 0 {
        return Err(LlmTensorFitError::NoGroups);
    }
    if requested == 0 {
        return Err(LlmTensorFitError::InvalidSampleCount);
    }
    if requested == 1 {
        return Ok(vec![0]);
    }
    let mut ordinals = Vec::with_capacity(requested.min(total_groups));
    for sample in 0..requested {
        let numerator = sample
            .checked_mul(total_groups - 1)
            .ok_or(LlmTensorFitError::ArithmeticOverflow)?;
        let ordinal = numerator / (requested - 1);
        if ordinals.last().copied() != Some(ordinal) {
            ordinals.push(ordinal);
        }
    }
    Ok(ordinals)
}

fn prefix_sums(sorted: &[f64]) -> Result<(Vec<f64>, Vec<f64>), LlmTensorFitError> {
    let mut prefix = Vec::with_capacity(sorted.len() + 1);
    let mut squared = Vec::with_capacity(sorted.len() + 1);
    prefix.push(0.0);
    squared.push(0.0);
    for &value in sorted {
        prefix.push(prefix.last().copied().unwrap_or(0.0) + value);
        squared.push(squared.last().copied().unwrap_or(0.0) + value * value);
    }
    ensure_finite(&[prefix[sorted.len()], squared[sorted.len()]])?;
    Ok((prefix, squared))
}

fn partition_error(
    prefix: &[f64],
    squared: &[f64],
    boundaries: [usize; 3],
) -> Result<f64, LlmTensorFitError> {
    let mut error = 0.0_f64;
    for (start, end) in partition_ranges(prefix.len() - 1, boundaries) {
        let sum = segment_sum(prefix, start, end);
        let square_sum = segment_sum(squared, start, end);
        error += (square_sum - sum * sum / count_as_f64(end - start)?).max(0.0);
    }
    Ok(error)
}

fn partition_ranges(length: usize, boundaries: [usize; 3]) -> [(usize, usize); 4] {
    [
        (0, boundaries[0]),
        (boundaries[0], boundaries[1]),
        (boundaries[1], boundaries[2]),
        (boundaries[2], length),
    ]
}

fn segment_sum(prefix: &[f64], start: usize, end: usize) -> f64 {
    prefix[end] - prefix[start]
}

fn ensure_finite(values: &[f64]) -> Result<(), LlmTensorFitError> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(LlmTensorFitError::ArithmeticOverflow)
    }
}

fn count_as_f64(count: usize) -> Result<f64, LlmTensorFitError> {
    u32::try_from(count)
        .map(f64::from)
        .map_err(|_| LlmTensorFitError::ArithmeticOverflow)
}

#[cfg(test)]
mod additive_active_set_tests {
    use super::{additive_candidates, additive_error, AdditiveFitFace};

    fn face_error(sums: [f64; 4], index: usize) -> (AdditiveFitFace, f64) {
        let counts = [2, 2, 2, 2];
        let square_sum = sums.iter().map(|sum| sum * sum / 2.0).sum();
        let candidate = additive_candidates(counts, sums).unwrap()[index].unwrap();
        (
            candidate.face,
            additive_error(counts, sums, square_sum, candidate.levels).unwrap(),
        )
    }

    #[test]
    fn every_additive_cone_face_has_an_exact_fixture() {
        assert_eq!(
            face_error([-8.0, -2.0, 2.0, 8.0], 0),
            (AdditiveFitFace::Interior, 0.0)
        );
        assert_eq!(
            face_error([-6.0, 0.0, 0.0, 6.0], 1),
            (AdditiveFitFace::MiddleCoincident, 0.0)
        );
        assert_eq!(
            face_error([-4.0, -4.0, 4.0, 4.0], 2),
            (AdditiveFitFace::PairedCoincident, 0.0)
        );
        assert_eq!(
            face_error([10.0, 10.0, 10.0, 10.0], 3),
            (AdditiveFitFace::AllCoincident, 0.0)
        );
    }
}
