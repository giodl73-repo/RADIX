//! Reference model for Dimensional Bit Computing.
//!
//! [`DimBit<N>`] is a vertex of the Boolean hypercube `B^N`. Coordinate zero
//! is the least-significant coordinate, so `(x, y, z)` has the integer value
//! `x + 2y + 4z`.

use std::array;
use std::error::Error;
use std::fmt;
use std::ops::{BitAnd, BitOr, BitXor, Not};

mod algorithms;
mod atomic;
mod bounded_view;
mod compositional_language_encoding;
mod dual_view;
mod feature_policy;
mod feature_switching;
mod gf4;
mod gf4_elimination;
mod gf4_erasure;
mod gf4_trace;
mod lazy_view;
mod llm_kernel_bakeoff;
mod llm_quantization;
mod llm_tensor_fit;
mod llm_whole_model_quality;
mod row_plane_runtime;
mod squarebit_native_operators;
mod squaregrid;
mod squaresistor_compact;
mod squareword;
mod state_bakeoff;
mod state_matrix;
mod static_policy;
mod tagged_quantity;
mod view_corpus;
mod view_corpus_text;
mod view_workloads;
mod workloads;

pub use algorithms::{
    binary_search, insertion_sort, linear_search, radix_sort_u16, AlgorithmCost, RadixModel,
    SearchOutcome, SymbolStorage,
};
pub use atomic::{
    AtomicSquarebit, AtomicSquarebitError, AtomicTransition, CompareExchangeOutcome,
    GuardedExchangeOutcome, TransitionStats,
};
pub use bounded_view::{
    trace_bounded_view_program, trace_bounded_view_program_with_replacement, BoundedViewCost,
    BoundedViewError, BoundedViewTrace, ViewReplacementPolicy,
};
pub use compositional_language_encoding::{
    compositional_corpus_record, compositional_latency_noise_fraction, compositional_split_record,
    derive_language_classification, determine_compositional_language_encoding_acceptance,
    run_compositional_language_encoding_bakeoff, serialize_compositional_language_encoding_report,
    CompositionalAccuracyCounts, CompositionalCorpusDecision, CompositionalCorpusExample,
    CompositionalCorpusKind, CompositionalCorpusRecord, CompositionalDistributionSummaryU64,
    CompositionalEditLocality, CompositionalEncodingAliasRecord, CompositionalEncodingKind,
    CompositionalEncodingMeasurement, CompositionalHostEnvironment,
    CompositionalLanguageClassification, CompositionalLanguageDecision,
    CompositionalLanguageEncodingAcceptance, CompositionalLanguageEncodingError,
    CompositionalLanguageEncodingMode, CompositionalLanguageEncodingReport,
    CompositionalLearningHyperparameters, CompositionalMeaning, CompositionalMeasurementKey,
    CompositionalSplitKind, EventAgent, EventMeaning, EventPatientClass, EventPredicate,
    EventTemplate, EventTense, NavigationCount, NavigationDirection, NavigationManner,
    NavigationMeaning, NavigationPrimitive, SemanticPolarity,
    COMPOSITIONAL_LANGUAGE_ENCODING_ARTIFACT_ROOT, COMPOSITIONAL_LANGUAGE_ENCODING_SCHEMA_VERSION,
};
pub use dual_view::{
    trace_dual_view_program, DualViewCost, DualViewError, DualViewPolicy, DualViewTrace,
    StateViewObservation, StateViewOperation,
};
pub use feature_policy::{
    evaluate_feature_view_policy_holdout, extract_view_access_features, FeatureClassModel,
    FeatureClassOracle, FeaturePolicyError, FeaturePolicyHoldout, FeatureTraceDecision,
    ViewAccessClass, ViewAccessFeatures,
};
pub use feature_switching::{
    assess_feature_policy_switching, DeploymentComparison, FeatureDeploymentCosts,
    FeatureSwitchingAssessment, FeatureSwitchingError, FeatureTransitionStep,
};
pub use gf4::{Gf4, Gf4Error, Gf4Matrix, Gf4MatrixError};
pub use gf4_elimination::{
    is_gf4_rref, rref_gf4, rref_packed_gf4, rref_squaregrid_gf4, Gf4EliminationBackend,
    Gf4EliminationCost, Gf4EliminationError, Gf4EliminationOutcome,
};
pub use gf4_erasure::{
    encode_gf4_erasure_42, gf4_erasure_42_generator, recover_gf4_erasure_42, Gf4Erasure42Error,
    Gf4Erasure42Outcome,
};
pub use gf4_trace::{
    trace_gf4_matrix_multiply, trace_gf4_multiply, Gf4Lowering, Gf4LoweringCost,
    Gf4MatrixMultiplyTrace, Gf4MultiplyTrace,
};
pub use lazy_view::{trace_lazy_view_program, LazyViewCost, LazyViewPolicy, LazyViewTrace};
pub use llm_kernel_bakeoff::{
    compare_kernel_measurements, determine_report_acceptance, execute_kernel_once,
    generate_activation_vector, generate_sqk1_artifact, kernel_measurement_dominates,
    kernel_noise_fraction, kernel_noise_fraction_f64, pack_two_bit_ordinals, parse_sqk1_artifact,
    reference_owner_output, run_llm_kernel_bakeoff, serialize_llm_kernel_bakeoff_report,
    unpack_two_bit_ordinals, write_sqk1_artifact, ArtifactGenerationReport, AxisAliasCheck,
    DistributionSummaryF64, DistributionSummaryU64, GeneratedSqk1Artifact, HostEnvironment,
    KernelBakeoffAcceptance, KernelBakeoffMode, KernelBakeoffReport, KernelCacheLane,
    KernelCaseDescriptor, KernelComparison, KernelExecution, KernelId, KernelMeasurement,
    KernelSimdBackend, KernelTimingMode, LlmKernelBakeoffError, MatchedAdditiveFinding,
    QuantizedKernelCase, Sqk1Artifact, Sqk1ArtifactId, Sqk1ArtifactRecord, Sqk1Lane,
    Sqk1RepresentationTag, Sqk1TargetValidation, Sqk1TensorTag, LLM_KERNEL_BAKEOFF_SCHEMA_VERSION,
    SQK1_ARTIFACT_ROOT, SQK1_FILE_HEADER_BYTES, SQK1_MAGIC, SQK1_RECORD_COUNT,
    SQK1_RECORD_HEADER_BYTES, SQK1_SCHEMA_VERSION, SQK1_TRAILING_DIGEST_BYTES,
};
pub use llm_quantization::{
    trace_axis_additive_matvec, trace_axis_interaction_matvec, trace_grouped_axis_dot,
    trace_grouped_interaction_dot, trace_grouped_lookup_dot, trace_grouped_packed_bitplane_dot,
    trace_lookup_matvec, trace_uniform_int2_matvec, AxisAdditiveCodebook, AxisInteractionCodebook,
    FourStateCodebook, LlmGroupedDotCost, LlmGroupedDotTrace, LlmMatVecCost, LlmMatVecTrace,
    LlmQuantizationError, UniformInt2Codebook,
};
pub use llm_tensor_fit::{
    fit_four_levels, fit_four_levels_oracle, fit_optimal_additive_levels,
    fit_optimal_additive_levels_instrumented, fit_optimal_additive_levels_oracle,
    project_additive_codebook, stratified_ordinals, AdditiveCodebookProjection, AdditiveFitFace,
    AdditiveFitFaceInstrumentation, AdditiveFitInstrumentation, FourLevelFit, LlmTensorFitError,
    OptimalAdditiveFit,
};
pub use llm_whole_model_quality::{
    build_token_blocks, compute_group_decisions, evaluate_paired_position_metrics,
    evaluation_artifact_manifest, join_corpus_rows, load_text_rows_from_parquet_bytes,
    projection_tensor_specs, quantize_optimal_additive_group, quantize_uniform_affine_group,
    quantize_unrestricted_four_level_group, run_whole_model_quality,
    serialize_whole_model_quality_report, serialized_bit_accounting, tokenize_joined_text,
    verify_artifact_bytes, AdditiveEligibility, AdditiveGroupQuantization, ArtifactSpec,
    BlockMetrics, DominancePair, EvaluationCorpusManifest, ExactModelComparison, FrozenLlamaConfig,
    GroupDecision, LlmWholeModelQualityError, ModelMetrics, ModelVariantId, ModelVariantKind,
    PairedPositionMetrics, ProjectionTensorSpec, ReportAcceptance, SerializedBitAccounting,
    TokenBlock, TokenBlockManifest, UniformAffineGroupQuantization, VariantReport,
    VerifiedArtifact, WholeModelEvaluationMode, WholeModelQualityReport, BLOCK_TOKEN_COUNT,
    CORPUS_CONFIGURATION, CORPUS_REPOSITORY, CORPUS_REVISION, CORPUS_SPLIT, FROZEN_LAYER_COUNT,
    FROZEN_QUANTIZED_TENSOR_COUNT, FROZEN_WIKITEXT_ROW_COUNT, GROUP_SIZES, MODEL_REPOSITORY,
    MODEL_REVISION, PROJECTION_SUFFIXES, SCORED_TOKENS_PER_BLOCK,
    WHOLE_MODEL_QUALITY_SCHEMA_VERSION,
};
pub use row_plane_runtime::{
    determine_row_plane_report_acceptance, execute_row_plane_workload, planes_to_rows,
    row_plane_measurement_dominates, row_plane_noise_fraction, row_plane_workload_matrix,
    rows_to_planes, run_row_plane_runtime_bakeoff, serialize_row_plane_runtime_report,
    BitPlaneState, EagerDualState, PackedNibbleState, RowPlaneBrightSpotDecision,
    RowPlaneConversionDirection, RowPlaneConversionFootprint, RowPlaneConversionMeasurement,
    RowPlaneDensityDecision, RowPlaneExecutionCost, RowPlaneExecutionTrace,
    RowPlaneHostEnvironment, RowPlaneOracleEvaluation, RowPlanePhaseOrientation,
    RowPlanePhaseSelectorFeatures, RowPlanePolicyMeasurement, RowPlaneRuntimeAcceptance,
    RowPlaneRuntimeDensity, RowPlaneRuntimeError, RowPlaneRuntimeMode, RowPlaneRuntimePolicy,
    RowPlaneRuntimeReport, RowPlaneRuntimeWorkload, RowPlaneWorkloadKey,
    RuntimeDistributionSummaryU64, ROW_PLANE_RUNTIME_ARTIFACT_ROOT,
    ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES, ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
    ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES, ROW_PLANE_RUNTIME_DIMENSIONS,
    ROW_PLANE_RUNTIME_DUAL_BYTES, ROW_PLANE_RUNTIME_ITEMS, ROW_PLANE_RUNTIME_PLANE_BYTES,
    ROW_PLANE_RUNTIME_ROW_BYTES, ROW_PLANE_RUNTIME_SCHEMA_VERSION,
};
pub use squarebit_native_operators::{
    analyze_squarebit_native_operators, enumerate_squarebit_native_input_transitions,
    enumerate_squarebit_native_truth_table, generate_squarebit_native_operator_reference_report,
    serialize_squarebit_native_operator_report, synthetic_squarebit_native_operator_packet, Area,
    ImplementationCounts, Length, NamedSharedElement, NativeAdmission, NativeBreakEvenSummary,
    NativeCircuitInstance, NativeCircuitInstanceKind, NativeCircuitNet, NativeCircuitNetwork,
    NativeCircuitPin, NativeCircuitPort, NativeCompactArcTrace, NativeOperatorImplementationReport,
    NativeOperatorInput, NativeOperatorInputTransition, NativeOperatorOutput, NativeOperatorRatios,
    NativeOperatorSummary, NativeOperatorSyntheticCoefficients, NativeOperatorTransitionReport,
    NativeOperatorTruthTableEntry, NativeOutputClassifier, NativeOutputClassifierKind,
    NativeRouteSegment, NativeSweepAnalysis, NativeSweepCandidatePoint, NativeSweepPoint,
    NetBoundary, OperatorImplementationKind, OutputLoadProfile, ParetoClassification,
    PinCapacitance, PortDirection, RouteEstimate, SharedElementKind, SignalKind,
    SquarebitNativeOperator, SquarebitNativeOperatorError, SquarebitNativeOperatorPacket,
    SquarebitNativeOperatorReference, SquarebitNativeOperatorReport, SweepDimension,
};
pub use squaregrid::{SquareByte, SquareGrid, SquareGridError};
pub use squaresistor_compact::{
    generate_squaresistor_compact_reference_report, serialize_squaresistor_compact_report,
    simulate_scalar_collapse_control, simulate_squaresistor_vector_sweep,
    synthetic_asymmetric_squaresistor_packet, synthetic_balanced_squaresistor_packet,
    synthetic_negative_cross_squaresistor_packet, synthetic_positive_cross_squaresistor_packet,
    synthetic_variation_corner_squaresistor_packet, AlphaPowerChannelParameters,
    AlphaPowerDriveCoefficient, Capacitance, CapacitiveCouplingMatrix, Charge, CouplingMetrics,
    Current, CurrentThresholds, DcStateResult, DigitalVoltageLevels, DrainLoadParameters, Energy,
    GateConductanceMatrix, InverseVoltage, KelvinPerWatt, Power, Ratio, Resistance,
    SharedSourceParameters, SolverDiagnostics, SolverSettings, SquaresistorClassification,
    SquaresistorCompactError, SquaresistorCompactReport, SquaresistorControlMode,
    SquaresistorDcSweep, SquaresistorParameterPacket, SquaresistorReportEntry,
    SquaresistorScalarCollapseSweep, SquaresistorScalarReportEntry, SquaresistorState,
    SquaresistorTransition, SquaresistorVectorReportEntry, SquaresistorVectorSweep,
    StaticCouplingParameters, Temperature, TerminalEnergy, ThermalCouplingParameters, Time,
    Transconductance, TransientSample, TransitionResult, TransitionTiming, Voltage,
    VoltagePerKelvin,
};
pub use squareword::{LaneAddResult, SquareWord};
pub use state_bakeoff::{
    trace_graph_state_round, trace_workflow_claim, StateBakeoffError, StateBakeoffTrace,
    StateLowering, StateLoweringCost,
};
pub use state_matrix::{
    ItemRelation, StateConstraint, StateMatrix, StateMatrixCost, StateMatrixError,
    StatePlaneSummary, StatePropagationTrace, StateRoundTrace, StateTransition,
    StateTransitionOutcome, StateTransitionTrace,
};
pub use static_policy::{
    evaluate_static_view_policy_holdout, StaticPolicyCandidateLoss, StaticPolicyError,
    StaticPolicyHoldout, ViewLossTerm,
};
pub use tagged_quantity::{
    ConversionRule, DescriptorId, ProvenanceMerge, QuantityDescriptor, QuantityKind, SiDimension,
    SourceMergePolicy, TaggedQuantity32, TaggedQuantityEnvelope, TaggedQuantityError,
    TaggedQuantityOutcome, TaggedQuantityRegistry, TaggedSource, TaggedUnit,
};
pub use view_corpus::{
    analyze_view_trace_corpus, OptimizationDirection, ViewCorpusAnalysis,
    ViewCorpusCandidateSummary, ViewCorpusError, ViewCostMetric, ViewObjective, ViewPolicyKey,
    ViewTraceCorpus, ViewTraceOrigin, ViewTraceRecord, VIEW_TRACE_CORPUS_SCHEMA_VERSION,
};
pub use view_corpus_text::{
    parse_view_trace_corpus_text, serialize_view_trace_corpus_text, ViewCorpusTextError,
    ViewCorpusTextLimits,
};
pub use view_workloads::{
    generate_view_workload, trace_view_program_bakeoff, trace_view_workload_bakeoff,
    ViewPolicyCandidate, ViewWorkloadBakeoff, ViewWorkloadError, ViewWorkloadFamily,
};
pub use workloads::{
    LifecycleCost, PopOutcome, PushOutcome, QueueSlot, QueueSlotError, QueueSlotModel, SlotState,
    SlotTransitionOutcome,
};

/// Maximum dimensionality represented by the reference value type.
pub const MAX_DIMENSIONS: usize = u128::BITS as usize;

/// Maximum dimension for materializing a complete Gray cycle.
pub const MAX_ENUMERATED_DIMENSIONS: usize = 20;

/// A validated vertex of the Boolean hypercube `B^N`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DimBit<const N: usize> {
    value: u128,
}

impl<const N: usize> DimBit<N> {
    pub(crate) const fn from_validated_value(value: u128) -> Self {
        Self { value }
    }

    /// Constructs a value from its packed integer representation.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is unsupported or `value` does not fit in
    /// `N` coordinates.
    pub fn new(value: u128) -> Result<Self, DimBitError> {
        validate_dimensions::<N>()?;
        if value & !mask::<N>() != 0 {
            return Err(DimBitError::ValueOutOfRange {
                value,
                dimensions: N,
            });
        }
        Ok(Self { value })
    }

    /// Constructs a value from coordinates ordered `(x, y, z, ...)`.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is unsupported.
    pub fn from_coordinates(coordinates: [bool; N]) -> Result<Self, DimBitError> {
        validate_dimensions::<N>()?;
        let value = coordinates
            .into_iter()
            .enumerate()
            .fold(0_u128, |packed, (axis, bit)| {
                packed | (u128::from(bit) << axis)
            });
        Ok(Self { value })
    }

    /// Returns the packed integer representation.
    #[must_use]
    pub const fn value(self) -> u128 {
        self.value
    }

    /// Returns the number of state dimensions.
    #[must_use]
    pub const fn dimensions(self) -> usize {
        N
    }

    /// Returns coordinates ordered `(x, y, z, ...)`.
    #[must_use]
    pub fn coordinates(self) -> [bool; N] {
        array::from_fn(|axis| self.value & (1_u128 << axis) != 0)
    }

    /// Reads one coordinate.
    ///
    /// # Errors
    ///
    /// Returns an error when `axis` is outside `0..N`.
    pub fn coordinate(self, axis: usize) -> Result<bool, DimBitError> {
        validate_axis::<N>(axis)?;
        Ok(self.value & (1_u128 << axis) != 0)
    }

    /// Complements one coordinate.
    ///
    /// # Errors
    ///
    /// Returns an error when `axis` is outside `0..N`.
    pub fn flip(self, axis: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(axis)?;
        Ok(Self {
            value: self.value ^ (1_u128 << axis),
        })
    }

    /// Reorders every coordinate according to `axes`.
    ///
    /// Output coordinate `i` receives input coordinate `axes[i]`.
    ///
    /// # Errors
    ///
    /// Returns an error unless `axes` is a permutation of `0..N`.
    pub fn permute(self, axes: [usize; N]) -> Result<Self, DimBitError> {
        let mut seen = [false; N];
        for &axis in &axes {
            validate_axis::<N>(axis)?;
            if seen[axis] {
                return Err(DimBitError::InvalidPermutation);
            }
            seen[axis] = true;
        }

        let mut value = 0_u128;
        for (output, input) in axes.into_iter().enumerate() {
            if self.value & (1_u128 << input) != 0 {
                value |= 1_u128 << output;
            }
        }
        Ok(Self { value })
    }

    /// Exchanges two coordinates.
    ///
    /// # Errors
    ///
    /// Returns an error when either axis is outside `0..N`.
    pub fn swap(self, first: usize, second: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(first)?;
        validate_axis::<N>(second)?;
        let mut axes = array::from_fn(|axis| axis);
        axes.swap(first, second);
        self.permute(axes)
    }

    /// Flips `target` exactly when `control` is one.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid axes or when control equals target.
    pub fn controlled_flip(self, control: usize, target: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(control)?;
        validate_axis::<N>(target)?;
        if control == target {
            return Err(DimBitError::ControlEqualsTarget { axis: control });
        }
        if self.coordinate(control)? {
            self.flip(target)
        } else {
            Ok(self)
        }
    }

    /// Returns the Hamming distance to another value of the same dimension.
    #[must_use]
    pub const fn hamming_distance(self, other: Self) -> u32 {
        (self.value ^ other.value).count_ones()
    }
}

impl DimBit<2> {
    /// Rotates a Squarebit clockwise by one quarter turn.
    #[must_use]
    pub const fn rotate_right(self) -> Self {
        let x = self.value & 1;
        let y = (self.value >> 1) & 1;
        Self {
            value: y | ((x ^ 1) << 1),
        }
    }

    /// Rotates a Squarebit counterclockwise by one quarter turn.
    #[must_use]
    pub const fn rotate_left(self) -> Self {
        let x = self.value & 1;
        let y = (self.value >> 1) & 1;
        Self {
            value: (y ^ 1) | (x << 1),
        }
    }
}

impl<const N: usize> BitAnd for DimBit<N> {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value & rhs.value,
        }
    }
}

impl<const N: usize> BitOr for DimBit<N> {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value | rhs.value,
        }
    }
}

impl<const N: usize> BitXor for DimBit<N> {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value ^ rhs.value,
        }
    }
}

impl<const N: usize> Not for DimBit<N> {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self {
            value: !self.value & mask::<N>(),
        }
    }
}

impl<const N: usize> fmt::Display for DimBit<N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for axis in 0..N {
            let coordinate = u8::from(self.value & (1_u128 << axis) != 0);
            write!(formatter, "{coordinate}")?;
        }
        Ok(())
    }
}

/// Materializes the reflected Gray cycle for `B^N`.
///
/// Consecutive values, including the final and first values, differ on exactly
/// one coordinate.
///
/// # Errors
///
/// Returns an error when `N` is unsupported or too large to enumerate safely.
pub fn gray_cycle<const N: usize>() -> Result<Vec<DimBit<N>>, DimBitError> {
    validate_dimensions::<N>()?;
    if N > MAX_ENUMERATED_DIMENSIONS {
        return Err(DimBitError::EnumerationTooLarge {
            dimensions: N,
            maximum: MAX_ENUMERATED_DIMENSIONS,
        });
    }
    let count = 1_usize << N;
    (0..count)
        .map(|value| {
            let gray = value ^ (value >> 1);
            DimBit::new(gray as u128)
        })
        .collect()
}

const fn mask<const N: usize>() -> u128 {
    if N == MAX_DIMENSIONS {
        u128::MAX
    } else if N == 0 || N > MAX_DIMENSIONS {
        0
    } else {
        (1_u128 << N) - 1
    }
}

fn validate_dimensions<const N: usize>() -> Result<(), DimBitError> {
    if N == 0 || N > MAX_DIMENSIONS {
        Err(DimBitError::UnsupportedDimensions {
            dimensions: N,
            maximum: MAX_DIMENSIONS,
        })
    } else {
        Ok(())
    }
}

fn validate_axis<const N: usize>(axis: usize) -> Result<(), DimBitError> {
    validate_dimensions::<N>()?;
    if axis >= N {
        Err(DimBitError::AxisOutOfRange {
            axis,
            dimensions: N,
        })
    } else {
        Ok(())
    }
}

/// Validation failures for dimensional-bit values and gates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DimBitError {
    /// The requested type dimension cannot be represented by this model.
    UnsupportedDimensions { dimensions: usize, maximum: usize },
    /// A packed integer has set bits outside the declared dimension.
    ValueOutOfRange { value: u128, dimensions: usize },
    /// An operation addressed a coordinate outside the value.
    AxisOutOfRange { axis: usize, dimensions: usize },
    /// An axis order was not a complete permutation.
    InvalidPermutation,
    /// A controlled flip attempted to use one axis for both roles.
    ControlEqualsTarget { axis: usize },
    /// Enumerating the complete state space would exceed the reference bound.
    EnumerationTooLarge { dimensions: usize, maximum: usize },
}

impl fmt::Display for DimBitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedDimensions {
                dimensions,
                maximum,
            } => write!(
                formatter,
                "dimension B^{dimensions} is unsupported; expected 1..={maximum}"
            ),
            Self::ValueOutOfRange { value, dimensions } => {
                write!(formatter, "value {value} does not fit in B^{dimensions}")
            }
            Self::AxisOutOfRange { axis, dimensions } => {
                write!(formatter, "axis {axis} is outside B^{dimensions}")
            }
            Self::InvalidPermutation => write!(formatter, "axes are not a permutation"),
            Self::ControlEqualsTarget { axis } => {
                write!(formatter, "control and target are both axis {axis}")
            }
            Self::EnumerationTooLarge {
                dimensions,
                maximum,
            } => write!(
                formatter,
                "enumerating B^{dimensions} exceeds the configured maximum B^{maximum}"
            ),
        }
    }
}

impl Error for DimBitError {}
