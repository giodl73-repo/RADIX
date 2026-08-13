#![allow(
    clippy::assigning_clones,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::if_not_else,
    clippy::match_same_arms,
    clippy::missing_errors_doc,
    clippy::module_name_repetitions,
    clippy::must_use_candidate,
    clippy::redundant_closure,
    clippy::similar_names,
    clippy::struct_excessive_bools,
    clippy::too_many_lines,
    clippy::unnested_or_patterns
)]

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::fmt::Write as _;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

pub const ROW_PLANE_RUNTIME_SCHEMA_VERSION: &str = "row-plane-runtime-v1";
pub const ROW_PLANE_RUNTIME_ITEMS: usize = 128;
pub const ROW_PLANE_RUNTIME_DIMENSIONS: usize = 4;
pub const ROW_PLANE_RUNTIME_ROW_BYTES: usize = 64;
pub const ROW_PLANE_RUNTIME_PLANE_BYTES: usize = 64;
pub const ROW_PLANE_RUNTIME_DUAL_BYTES: usize = 128;
pub const ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES: usize = 64;
pub const ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES: usize = 64;
pub const ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES: usize = 128;
pub const ROW_PLANE_RUNTIME_ARTIFACT_ROOT: &str = r"target\research\row-plane-runtime";

const DIM_PRESENT: u8 = 0b0001;
const DIM_CLAIMED: u8 = 0b0010;
const DIM_COMPLETE: u8 = 0b0100;
const DIM_FAILED: u8 = 0b1000;
const BLOCKED_ITEM: usize = ROW_PLANE_RUNTIME_ITEMS - 1;
const SUPPORT_LENGTHS: [usize; 5] = [1, 16, 64, 256, 1024];
const PRIMARY_PHASE_SHIFT_LENGTHS: [usize; 4] = [16, 64, 256, 1024];
const PRIMARY_ROW_PLANE_LENGTH: usize = 1024;
const ALTERNATING_PHASE_COUNT: usize = 32;
const QUICK_PHASE_LENGTH: usize = 64;
const ACCEPTED_SAMPLE_COUNT: usize = 30;
const QUICK_SAMPLE_COUNT: usize = 7;
const ACCEPTED_TARGET_SAMPLE_NS: u64 = 20_000_000;
const QUICK_TARGET_SAMPLE_NS: u64 = 2_000_000;
const CALIBRATION_HEADROOM_NUMERATOR: u64 = 2;
const CALIBRATION_HEADROOM_DENOMINATOR: u64 = 1;
const RANDOM_ORDER_SEED_ACCEPTED: u64 = 0x6d8f_4b2a_99c1_27ef;
const RANDOM_ORDER_SEED_QUICK: u64 = 0x0f73_2ce1_9a54_b782;
const SECOND_PROCESS_HOLD_REASON: &str =
    "accepted mode still requires a second independent process";

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RowPlaneRuntimeDensity {
    Sparse,
    Medium,
    Dense,
}

impl RowPlaneRuntimeDensity {
    pub const ALL: [Self; 3] = [Self::Sparse, Self::Medium, Self::Dense];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Sparse => "sparse",
            Self::Medium => "medium",
            Self::Dense => "dense",
        }
    }

    const fn active_items(self) -> usize {
        match self {
            Self::Sparse => 16,
            Self::Medium => 64,
            Self::Dense => 112,
        }
    }

    const fn selection_items(self) -> usize {
        match self {
            Self::Sparse => 8,
            Self::Medium => 32,
            Self::Dense => 64,
        }
    }

    const fn seed(self) -> usize {
        match self {
            Self::Sparse => 7,
            Self::Medium => 29,
            Self::Dense => 61,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RowPlaneRuntimeWorkload {
    RowLifecycle,
    PlaneEligibility,
    PhaseShift,
    AlternatingFailure,
}

impl RowPlaneRuntimeWorkload {
    pub const ALL: [Self; 4] = [
        Self::RowLifecycle,
        Self::PlaneEligibility,
        Self::PhaseShift,
        Self::AlternatingFailure,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RowLifecycle => "row-lifecycle",
            Self::PlaneEligibility => "plane-eligibility",
            Self::PhaseShift => "phase-shift",
            Self::AlternatingFailure => "alternating-failure",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RowPlaneRuntimePolicy {
    FixedRow,
    FixedPlane,
    EagerDual,
    Selected,
    Oracle,
}

impl RowPlaneRuntimePolicy {
    pub const MEASURED: [Self; 4] = [
        Self::FixedRow,
        Self::FixedPlane,
        Self::EagerDual,
        Self::Selected,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::FixedRow => "FIXED-ROW",
            Self::FixedPlane => "FIXED-PLANE",
            Self::EagerDual => "EAGER-DUAL",
            Self::Selected => "SELECTED",
            Self::Oracle => "ORACLE",
        }
    }

    const fn phase_choice(self) -> Option<RowPlanePhaseOrientation> {
        match self {
            Self::FixedRow => Some(RowPlanePhaseOrientation::Row),
            Self::FixedPlane => Some(RowPlanePhaseOrientation::Plane),
            Self::EagerDual => Some(RowPlanePhaseOrientation::Dual),
            Self::Selected | Self::Oracle => None,
        }
    }

    fn from_label(label: &str) -> Result<Self, RowPlaneRuntimeError> {
        match label {
            "FIXED-ROW" => Ok(Self::FixedRow),
            "FIXED-PLANE" => Ok(Self::FixedPlane),
            "EAGER-DUAL" => Ok(Self::EagerDual),
            "SELECTED" => Ok(Self::Selected),
            "ORACLE" => Ok(Self::Oracle),
            _ => Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                field: "policy",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RowPlaneRuntimeMode {
    AcceptedRelease,
    QuickDiagnostic,
}

impl RowPlaneRuntimeMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::AcceptedRelease => "accepted-release",
            Self::QuickDiagnostic => "quick-diagnostic",
        }
    }

    #[must_use]
    pub const fn sample_count(self) -> usize {
        match self {
            Self::AcceptedRelease => ACCEPTED_SAMPLE_COUNT,
            Self::QuickDiagnostic => QUICK_SAMPLE_COUNT,
        }
    }

    #[must_use]
    pub const fn target_sample_ns(self) -> u64 {
        match self {
            Self::AcceptedRelease => ACCEPTED_TARGET_SAMPLE_NS,
            Self::QuickDiagnostic => QUICK_TARGET_SAMPLE_NS,
        }
    }

    #[must_use]
    pub const fn random_seed(self) -> u64 {
        match self {
            Self::AcceptedRelease => RANDOM_ORDER_SEED_ACCEPTED,
            Self::QuickDiagnostic => RANDOM_ORDER_SEED_QUICK,
        }
    }

    #[must_use]
    pub const fn allows_admission(self) -> bool {
        matches!(self, Self::AcceptedRelease)
    }

    fn from_label(label: &str) -> Result<Self, RowPlaneRuntimeError> {
        match label {
            "accepted-release" => Ok(Self::AcceptedRelease),
            "quick-diagnostic" => Ok(Self::QuickDiagnostic),
            _ => Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                field: "mode",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowPlaneRuntimeAcceptance {
    Accepted,
    Held { reason: String },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RowPlanePhaseSelectorFeatures {
    pub row_operation_count: u64,
    pub plane_operation_count: u64,
}

impl RowPlanePhaseSelectorFeatures {
    #[must_use]
    pub const fn selected_orientation(self) -> RowPlanePhaseOrientation {
        if self.row_operation_count >= self.plane_operation_count {
            RowPlanePhaseOrientation::Row
        } else {
            RowPlanePhaseOrientation::Plane
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RowPlanePhaseOrientation {
    Row,
    Plane,
    Dual,
}

impl RowPlanePhaseOrientation {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Plane => "plane",
            Self::Dual => "dual",
        }
    }

    fn from_label(label: &str) -> Result<Self, RowPlaneRuntimeError> {
        match label {
            "row" => Ok(Self::Row),
            "plane" => Ok(Self::Plane),
            "dual" => Ok(Self::Dual),
            _ => Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                field: "phase_orientation",
                value: label.to_owned(),
            }),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RowPlaneWorkloadKey {
    pub density: RowPlaneRuntimeDensity,
    pub workload: RowPlaneRuntimeWorkload,
    pub phase_length: usize,
}

impl RowPlaneWorkloadKey {
    #[must_use]
    pub fn label(self) -> String {
        format!(
            "{}:{}:l{}",
            self.density.label(),
            self.workload.label(),
            self.phase_length
        )
    }

    fn from_label(label: &str) -> Result<Self, RowPlaneRuntimeError> {
        let mut parts = label.split(':');
        let density =
            parts
                .next()
                .ok_or_else(|| RowPlaneRuntimeError::InvalidSerializedReportField {
                    field: "workload",
                    value: label.to_owned(),
                })?;
        let workload =
            parts
                .next()
                .ok_or_else(|| RowPlaneRuntimeError::InvalidSerializedReportField {
                    field: "workload",
                    value: label.to_owned(),
                })?;
        let phase_length =
            parts
                .next()
                .ok_or_else(|| RowPlaneRuntimeError::InvalidSerializedReportField {
                    field: "workload",
                    value: label.to_owned(),
                })?;
        if parts.next().is_some() || !phase_length.starts_with('l') {
            return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                field: "workload",
                value: label.to_owned(),
            });
        }
        Ok(Self {
            density: match density {
                "sparse" => RowPlaneRuntimeDensity::Sparse,
                "medium" => RowPlaneRuntimeDensity::Medium,
                "dense" => RowPlaneRuntimeDensity::Dense,
                _ => {
                    return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                        field: "density",
                        value: density.to_owned(),
                    })
                }
            },
            workload: match workload {
                "row-lifecycle" => RowPlaneRuntimeWorkload::RowLifecycle,
                "plane-eligibility" => RowPlaneRuntimeWorkload::PlaneEligibility,
                "phase-shift" => RowPlaneRuntimeWorkload::PhaseShift,
                "alternating-failure" => RowPlaneRuntimeWorkload::AlternatingFailure,
                _ => {
                    return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                        field: "workload",
                        value: workload.to_owned(),
                    })
                }
            },
            phase_length: phase_length[1..].parse().map_err(|_| {
                RowPlaneRuntimeError::InvalidSerializedReportField {
                    field: "phase_length",
                    value: phase_length.to_owned(),
                }
            })?,
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RowPlaneConversionFootprint {
    pub read_bytes: usize,
    pub write_bytes: usize,
    pub peak_live_bytes: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RowPlaneExecutionCost {
    pub phase_count: usize,
    pub operations_per_call: usize,
    pub row_operations: u64,
    pub plane_operations: u64,
    pub conversion_count: u64,
    pub conversion_read_bytes: usize,
    pub conversion_write_bytes: usize,
    pub conversion_bytes: usize,
    pub derived_plane_masks: u64,
    pub derived_row_reconstructions: u64,
    pub coherent_counterpart_writes: u64,
    pub resident_bytes: usize,
    pub peak_live_bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneExecutionTrace {
    pub workload: RowPlaneWorkloadKey,
    pub policy: RowPlaneRuntimePolicy,
    pub phase_orientations: Vec<RowPlanePhaseOrientation>,
    pub final_rows: PackedNibbleState,
    pub output_digest: String,
    pub cost: RowPlaneExecutionCost,
    pub setup_conversion_excluded: bool,
    pub result_conversion_excluded: bool,
    pub verification_checks_excluded: bool,
    pub eager_coherence_checks: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeDistributionSummaryU64 {
    pub sample_count: usize,
    pub median: u64,
    pub p5: u64,
    pub p95: u64,
    pub minimum: u64,
    pub mad: u64,
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum RowPlaneConversionDirection {
    RowsToPlanes,
    PlanesToRows,
}

impl RowPlaneConversionDirection {
    pub const ALL: [Self; 2] = [Self::RowsToPlanes, Self::PlanesToRows];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::RowsToPlanes => "rows-to-planes",
            Self::PlanesToRows => "planes-to-rows",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneConversionMeasurement {
    pub direction: RowPlaneConversionDirection,
    pub sample_count: usize,
    pub iterations_per_sample: usize,
    pub input_digest: String,
    pub output_digest: String,
    pub read_bytes: usize,
    pub write_bytes: usize,
    pub peak_live_bytes: usize,
    pub latency_ns_per_call: RuntimeDistributionSummaryU64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlanePolicyMeasurement {
    pub workload: RowPlaneWorkloadKey,
    pub policy: RowPlaneRuntimePolicy,
    pub sample_count: usize,
    pub iterations_per_sample: usize,
    pub phase_count: usize,
    pub operations_per_call: usize,
    pub phase_orientations: Vec<RowPlanePhaseOrientation>,
    pub preparation_ns_per_call: RuntimeDistributionSummaryU64,
    pub conversion_ns_per_call: RuntimeDistributionSummaryU64,
    pub total_latency_ns_per_call: RuntimeDistributionSummaryU64,
    pub total_latency_ns_per_operation: RuntimeDistributionSummaryU64,
    pub exact_cost: RowPlaneExecutionCost,
    pub warmup_output_digest: String,
    pub retained_output_digest: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneOracleEvaluation {
    pub workload: RowPlaneWorkloadKey,
    pub phase_orientations: Vec<RowPlanePhaseOrientation>,
    pub total_latency_ns_per_call_median: u64,
    pub total_latency_ns_per_operation_median: u64,
    pub output_digest: String,
    pub exact_cost: RowPlaneExecutionCost,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneDensityDecision {
    pub density: RowPlaneRuntimeDensity,
    pub row_lifecycle_selected_nondominated: bool,
    pub plane_eligibility_selected_nondominated: bool,
    pub phase_shift_strict_lengths: Vec<usize>,
    pub loses_to_eager_dual_in_every_phase_shift: bool,
    pub alternating_is_explicit_loss_or_tie: bool,
    pub passes: bool,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneBrightSpotDecision {
    pub matrix_complete: bool,
    pub selected_bright_spot: bool,
    pub hold_reason: Option<String>,
    pub per_density: Vec<RowPlaneDensityDecision>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneHostEnvironment {
    pub target_triple: String,
    pub target_arch: String,
    pub target_os: String,
    pub target_env: String,
    pub rustc_version: String,
    pub processor_identifier: String,
    pub available_parallelism: usize,
    pub logical_processor_count: usize,
    pub power_policy: String,
    pub release_profile: bool,
    pub thread_affinity_pinned: bool,
    pub pinned_logical_core: Option<usize>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RowPlaneRuntimeReport {
    pub schema: &'static str,
    pub tool_version: &'static str,
    pub source_build_identity: String,
    pub executable_sha256: String,
    pub build_configuration: String,
    pub cargo_lock_sha256: String,
    pub mode: RowPlaneRuntimeMode,
    pub acceptance: RowPlaneRuntimeAcceptance,
    pub benchmark_identity: String,
    pub randomized_order_seed: u64,
    pub benchmark_threads: usize,
    pub warmup_passes: usize,
    pub required_sample_ns: u64,
    pub host: RowPlaneHostEnvironment,
    pub conversions: Vec<RowPlaneConversionMeasurement>,
    pub measurements: Vec<RowPlanePolicyMeasurement>,
    pub oracle_evaluations: Vec<RowPlaneOracleEvaluation>,
    pub decision: RowPlaneBrightSpotDecision,
    pub second_process_ready: bool,
    pub second_process_reference_identity: Option<String>,
}

impl RowPlaneRuntimeReport {
    pub fn assert_accepted(&self) -> Result<(), RowPlaneRuntimeError> {
        match &self.acceptance {
            RowPlaneRuntimeAcceptance::Accepted => {}
            RowPlaneRuntimeAcceptance::Held { reason } => {
                return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
                    reason.clone(),
                ))
            }
        }
        if !self.mode.allows_admission() {
            return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
                "only accepted-release mode may admit a report".to_owned(),
            ));
        }
        if !self.second_process_ready {
            return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
                "accepted reports require second-process-compatible reproduction".to_owned(),
            ));
        }
        if !self.decision.selected_bright_spot {
            return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
                "selected policy did not satisfy the bright-spot rule".to_owned(),
            ));
        }
        Ok(())
    }

    pub fn apply_second_process_reproduction(
        &mut self,
        reference_report_text: &str,
    ) -> Result<(), RowPlaneRuntimeError> {
        let reference_summary = parse_report_reproduction_summary(reference_report_text)?;
        self.second_process_reference_identity = Some(reference_summary.benchmark_identity.clone());
        let current_summary = build_report_reproduction_summary(self)?;
        let override_hold_reason =
            compare_report_reproduction_summary(&current_summary, &reference_summary);
        self.second_process_ready = override_hold_reason.is_none();
        self.acceptance = determine_row_plane_report_acceptance(
            self.mode,
            &self.host,
            &self.decision,
            self.second_process_ready,
        );
        if let (Some(reason), RowPlaneRuntimeAcceptance::Held { reason: current }) =
            (override_hold_reason, &mut self.acceptance)
        {
            if current == SECOND_PROCESS_HOLD_REASON {
                *current = reason;
            }
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct PackedNibbleState {
    bytes: [u8; ROW_PLANE_RUNTIME_ROW_BYTES],
}

impl PackedNibbleState {
    #[must_use]
    pub const fn new(bytes: [u8; ROW_PLANE_RUNTIME_ROW_BYTES]) -> Self {
        Self { bytes }
    }

    #[must_use]
    pub const fn bytes(&self) -> &[u8; ROW_PLANE_RUNTIME_ROW_BYTES] {
        &self.bytes
    }

    #[must_use]
    pub fn item_value(self, item: usize) -> u8 {
        let byte = self.bytes[item / 2];
        if item.is_multiple_of(2) {
            byte & 0x0f
        } else {
            byte >> 4
        }
    }

    pub fn set_item_value(&mut self, item: usize, value: u8) {
        let slot = &mut self.bytes[item / 2];
        if item.is_multiple_of(2) {
            *slot = (*slot & 0xf0) | (value & 0x0f);
        } else {
            *slot = (*slot & 0x0f) | ((value & 0x0f) << 4);
        }
    }

    #[must_use]
    pub fn digest_hex(self) -> String {
        sha256_hex(&self.bytes)
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct BitPlaneState {
    planes: [u128; ROW_PLANE_RUNTIME_DIMENSIONS],
}

impl BitPlaneState {
    #[must_use]
    pub const fn new(planes: [u128; ROW_PLANE_RUNTIME_DIMENSIONS]) -> Self {
        Self { planes }
    }

    #[must_use]
    pub const fn planes(&self) -> &[u128; ROW_PLANE_RUNTIME_DIMENSIONS] {
        &self.planes
    }

    fn set_plane_bit(&mut self, dimension: usize, item: usize, value: bool) {
        let bit = 1_u128 << item;
        if value {
            self.planes[dimension] |= bit;
        } else {
            self.planes[dimension] &= !bit;
        }
    }

    #[must_use]
    fn row_value(self, item: usize) -> u8 {
        let mut value = 0_u8;
        for dimension in 0..ROW_PLANE_RUNTIME_DIMENSIONS {
            value |= (((self.planes[dimension] >> item) & 1) as u8) << dimension;
        }
        value
    }

    #[must_use]
    fn digest_hex(self) -> String {
        let mut bytes = [0_u8; ROW_PLANE_RUNTIME_PLANE_BYTES];
        for (index, plane) in self.planes.iter().copied().enumerate() {
            let encoded = plane.to_le_bytes();
            let offset = index * std::mem::size_of::<u128>();
            bytes[offset..offset + std::mem::size_of::<u128>()].copy_from_slice(&encoded);
        }
        sha256_hex(&bytes)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EagerDualState {
    rows: PackedNibbleState,
    planes: BitPlaneState,
}

impl EagerDualState {
    #[must_use]
    fn from_rows(rows: PackedNibbleState) -> Self {
        Self {
            rows,
            planes: rows_to_planes(rows).0,
        }
    }

    #[must_use]
    fn from_planes(planes: BitPlaneState) -> Self {
        Self {
            rows: planes_to_rows(planes).0,
            planes,
        }
    }

    #[must_use]
    fn is_coherent(self) -> bool {
        rows_to_planes(self.rows).0 == self.planes
    }
}

#[derive(Clone, Copy)]
enum WorkloadOperation {
    RowClaim { item: usize },
    PlaneClaim { selected_mask: u128 },
}

#[derive(Clone)]
struct WorkloadPhase {
    operations: Vec<WorkloadOperation>,
    selector_features: RowPlanePhaseSelectorFeatures,
}

#[derive(Clone)]
struct WorkloadProgram {
    key: RowPlaneWorkloadKey,
    initial_rows: PackedNibbleState,
    phases: Vec<WorkloadPhase>,
}

#[derive(Clone, Copy)]
enum RuntimeStorage {
    Rows(PackedNibbleState),
    Planes(BitPlaneState),
    Dual(EagerDualState),
}

impl RuntimeStorage {
    const fn resident_bytes(self) -> usize {
        match self {
            Self::Rows(_) | Self::Planes(_) => ROW_PLANE_RUNTIME_ROW_BYTES,
            Self::Dual(_) => ROW_PLANE_RUNTIME_DUAL_BYTES,
        }
    }
}

#[derive(Default)]
struct TimingObserver {
    conversion_ns: u128,
}

#[derive(Clone, Copy)]
struct TimedTraceSummary {
    total_latency_ns: u64,
    conversion_ns: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RowPlaneRuntimeError {
    Io(&'static str),
    UnsupportedHostTarget,
    OracleEvaluationOnly,
    InvalidPhaseLength {
        workload: RowPlaneRuntimeWorkload,
        phase_length: usize,
    },
    ArithmeticOverflow(&'static str),
    CoherenceViolation {
        phase: usize,
    },
    BenchmarkRejected,
    BenchmarkRejectedReason(String),
    MissingSerializedReportField(&'static str),
    InvalidSerializedReportField {
        field: &'static str,
        value: String,
    },
    MalformedSerializedReport,
}

impl fmt::Display for RowPlaneRuntimeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(message) => write!(formatter, "{message}"),
            Self::UnsupportedHostTarget => write!(
                formatter,
                "row/plane runtime bakeoff supports only x86_64-pc-windows-msvc"
            ),
            Self::OracleEvaluationOnly => write!(
                formatter,
                "ORACLE is evaluation-only and cannot execute without benchmark measurements"
            ),
            Self::InvalidPhaseLength {
                workload,
                phase_length,
            } => write!(
                formatter,
                "{} phase length {} is outside the frozen set",
                workload.label(),
                phase_length
            ),
            Self::ArithmeticOverflow(context) => {
                write!(
                    formatter,
                    "row/plane runtime arithmetic overflowed: {context}"
                )
            }
            Self::CoherenceViolation { phase } => {
                write!(formatter, "eager-dual views diverged after phase {phase}")
            }
            Self::BenchmarkRejected => write!(formatter, "row/plane runtime benchmark rejected"),
            Self::BenchmarkRejectedReason(reason) => write!(formatter, "{reason}"),
            Self::MissingSerializedReportField(field) => {
                write!(
                    formatter,
                    "serialized report is missing required field {field}"
                )
            }
            Self::InvalidSerializedReportField { field, value } => {
                write!(
                    formatter,
                    "serialized report field {field} is invalid: {value}"
                )
            }
            Self::MalformedSerializedReport => write!(formatter, "serialized report is malformed"),
        }
    }
}

impl Error for RowPlaneRuntimeError {}

pub fn row_plane_workload_matrix(mode: RowPlaneRuntimeMode) -> Vec<RowPlaneWorkloadKey> {
    let mut keys = Vec::new();
    match mode {
        RowPlaneRuntimeMode::AcceptedRelease => {
            for density in RowPlaneRuntimeDensity::ALL {
                for phase_length in SUPPORT_LENGTHS {
                    keys.push(RowPlaneWorkloadKey {
                        density,
                        workload: RowPlaneRuntimeWorkload::RowLifecycle,
                        phase_length,
                    });
                    keys.push(RowPlaneWorkloadKey {
                        density,
                        workload: RowPlaneRuntimeWorkload::PlaneEligibility,
                        phase_length,
                    });
                }
                for phase_length in PRIMARY_PHASE_SHIFT_LENGTHS {
                    keys.push(RowPlaneWorkloadKey {
                        density,
                        workload: RowPlaneRuntimeWorkload::PhaseShift,
                        phase_length,
                    });
                }
                keys.push(RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::AlternatingFailure,
                    phase_length: 1,
                });
            }
        }
        RowPlaneRuntimeMode::QuickDiagnostic => {
            let density = RowPlaneRuntimeDensity::Medium;
            keys.extend([
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::RowLifecycle,
                    phase_length: 1,
                },
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::PlaneEligibility,
                    phase_length: 1,
                },
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::RowLifecycle,
                    phase_length: QUICK_PHASE_LENGTH,
                },
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::PlaneEligibility,
                    phase_length: QUICK_PHASE_LENGTH,
                },
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::PhaseShift,
                    phase_length: QUICK_PHASE_LENGTH,
                },
                RowPlaneWorkloadKey {
                    density,
                    workload: RowPlaneRuntimeWorkload::AlternatingFailure,
                    phase_length: 1,
                },
            ]);
        }
    }
    keys
}

pub fn execute_row_plane_workload(
    workload: RowPlaneWorkloadKey,
    policy: RowPlaneRuntimePolicy,
) -> Result<RowPlaneExecutionTrace, RowPlaneRuntimeError> {
    if matches!(policy, RowPlaneRuntimePolicy::Oracle) {
        return Err(RowPlaneRuntimeError::OracleEvaluationOnly);
    }
    let program = build_workload_program(workload)?;
    let phase_orientations = phase_orientations_for_policy(&program, policy);
    let mut timing = TimingObserver::default();
    execute_with_program(&program, policy, &phase_orientations, &mut timing, false)
}

pub fn determine_row_plane_report_acceptance(
    mode: RowPlaneRuntimeMode,
    host: &RowPlaneHostEnvironment,
    decision: &RowPlaneBrightSpotDecision,
    second_process_ready: bool,
) -> RowPlaneRuntimeAcceptance {
    if !mode.allows_admission() {
        return RowPlaneRuntimeAcceptance::Held {
            reason: "quick diagnostic mode is bounded and cannot admit a result".to_owned(),
        };
    }
    if !host.release_profile {
        return RowPlaneRuntimeAcceptance::Held {
            reason: "accepted mode requires a release-profile build".to_owned(),
        };
    }
    if !decision.matrix_complete {
        return RowPlaneRuntimeAcceptance::Held {
            reason: "accepted mode requires the complete frozen work matrix".to_owned(),
        };
    }
    if !decision.selected_bright_spot {
        return RowPlaneRuntimeAcceptance::Held {
            reason: decision.hold_reason.clone().unwrap_or_else(|| {
                "selected policy did not satisfy the bright-spot rule".to_owned()
            }),
        };
    }
    if !second_process_ready {
        return RowPlaneRuntimeAcceptance::Held {
            reason: SECOND_PROCESS_HOLD_REASON.to_owned(),
        };
    }
    RowPlaneRuntimeAcceptance::Accepted
}

pub fn row_plane_noise_fraction(
    left: &RuntimeDistributionSummaryU64,
    right: &RuntimeDistributionSummaryU64,
) -> Result<f64, RowPlaneRuntimeError> {
    if left.median == 0 || right.median == 0 {
        return Err(RowPlaneRuntimeError::BenchmarkRejected);
    }
    Ok((left.mad as f64 / left.median as f64 + right.mad as f64 / right.median as f64).max(0.01))
}

pub fn row_plane_measurement_dominates(
    left: &RowPlanePolicyMeasurement,
    right: &RowPlanePolicyMeasurement,
) -> Result<bool, RowPlaneRuntimeError> {
    let noise = row_plane_noise_fraction(
        &left.total_latency_ns_per_operation,
        &right.total_latency_ns_per_operation,
    )?;
    let latency_no_worse = left.total_latency_ns_per_operation.median as f64
        <= right.total_latency_ns_per_operation.median as f64 * (1.0 + noise);
    let latency_strict = (left.total_latency_ns_per_operation.median as f64)
        < right.total_latency_ns_per_operation.median as f64 * (1.0 - noise);
    let resident_no_worse = left.exact_cost.resident_bytes <= right.exact_cost.resident_bytes;
    let resident_strict = left.exact_cost.resident_bytes < right.exact_cost.resident_bytes;
    let peak_no_worse = left.exact_cost.peak_live_bytes <= right.exact_cost.peak_live_bytes;
    let peak_strict = left.exact_cost.peak_live_bytes < right.exact_cost.peak_live_bytes;
    let conversion_no_worse = left.exact_cost.conversion_bytes <= right.exact_cost.conversion_bytes;
    let conversion_strict = left.exact_cost.conversion_bytes < right.exact_cost.conversion_bytes;
    Ok(latency_no_worse
        && resident_no_worse
        && peak_no_worse
        && conversion_no_worse
        && (latency_strict || resident_strict || peak_strict || conversion_strict))
}

pub fn run_row_plane_runtime_bakeoff(
    repo_root: &Path,
    mode: RowPlaneRuntimeMode,
) -> Result<RowPlaneRuntimeReport, RowPlaneRuntimeError> {
    let mut host = gather_host_environment()?;
    pin_benchmark_thread(&mut host);
    let source_build_identity = source_build_identity(repo_root)?;
    let executable_sha256 = current_executable_sha256()?;
    let build_configuration = normalized_build_configuration();
    let cargo_lock_sha256 = cargo_lock_sha256(repo_root)?;

    let baseline_rows = initial_rows_for_density(RowPlaneRuntimeDensity::Medium);
    let baseline_planes = rows_to_planes(baseline_rows).0;
    let conversions = vec![
        measure_conversion(
            RowPlaneConversionDirection::RowsToPlanes,
            baseline_rows,
            baseline_planes,
            mode,
        )?,
        measure_conversion(
            RowPlaneConversionDirection::PlanesToRows,
            baseline_rows,
            baseline_planes,
            mode,
        )?,
    ];

    let keys = row_plane_workload_matrix(mode);
    let mut programs = Vec::with_capacity(keys.len());
    for key in &keys {
        programs.push(build_workload_program(*key)?);
    }

    let mut work_items = Vec::new();
    for (index, _program) in programs.iter().enumerate() {
        for policy in RowPlaneRuntimePolicy::MEASURED {
            work_items.push((index, policy));
        }
    }
    shuffle_work_items(&mut work_items, mode.random_seed());

    let mut measurements = Vec::with_capacity(work_items.len());
    for (index, policy) in work_items {
        measurements.push(measure_policy(&programs[index], policy, mode)?);
    }
    measurements.sort_by_key(|measurement| {
        (
            measurement.workload.density,
            measurement.workload.workload,
            measurement.workload.phase_length,
            measurement.policy,
        )
    });

    let oracle_evaluations = compute_oracle_evaluations(mode, &measurements, &conversions)?;
    let decision = compute_bright_spot_decision(mode, &measurements)?;
    let acceptance = determine_row_plane_report_acceptance(mode, &host, &decision, false);
    let benchmark_identity = benchmark_identity(
        mode,
        &host,
        &measurements,
        &conversions,
        BenchmarkIdentityInputs {
            tool_version: env!("CARGO_PKG_VERSION"),
            source_build_identity: &source_build_identity,
            executable_sha256: &executable_sha256,
            build_configuration: &build_configuration,
            cargo_lock_sha256: &cargo_lock_sha256,
        },
    )?;

    Ok(RowPlaneRuntimeReport {
        schema: ROW_PLANE_RUNTIME_SCHEMA_VERSION,
        tool_version: env!("CARGO_PKG_VERSION"),
        source_build_identity,
        executable_sha256,
        build_configuration,
        cargo_lock_sha256,
        mode,
        acceptance,
        benchmark_identity,
        randomized_order_seed: mode.random_seed(),
        benchmark_threads: 1,
        warmup_passes: 1,
        required_sample_ns: mode.target_sample_ns(),
        host,
        conversions,
        measurements,
        oracle_evaluations,
        decision,
        second_process_ready: false,
        second_process_reference_identity: None,
    })
}

pub fn serialize_row_plane_runtime_report(
    report: &RowPlaneRuntimeReport,
) -> Result<String, RowPlaneRuntimeError> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "tool_version={}", report.tool_version)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "source_build_identity={}",
        report.source_build_identity
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "executable_sha256={}", report.executable_sha256)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "build_configuration={}",
        encode_value(&report.build_configuration)
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "cargo_lock_sha256={}", report.cargo_lock_sha256)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "mode={}", report.mode.label())
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "report_acceptance={}",
        match report.acceptance {
            RowPlaneRuntimeAcceptance::Accepted => "accepted",
            RowPlaneRuntimeAcceptance::Held { .. } => "held",
        }
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if let RowPlaneRuntimeAcceptance::Held { reason } = &report.acceptance {
        writeln!(output, "report_hold_reason={}", encode_value(reason))
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    writeln!(output, "benchmark_identity={}", report.benchmark_identity)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "randomized_order_seed={:#018x}",
        report.randomized_order_seed
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "benchmark_threads={}", report.benchmark_threads)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "warmup_passes={}", report.warmup_passes)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "required_sample_ns={}", report.required_sample_ns)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "target_triple={}", report.host.target_triple)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "target_arch={}", report.host.target_arch)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "target_os={}", report.host.target_os)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "target_env={}", report.host.target_env)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "rustc_version={}",
        encode_value(&report.host.rustc_version)
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "processor_identifier={}",
        encode_value(&report.host.processor_identifier)
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "available_parallelism={}",
        report.host.available_parallelism
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "logical_processor_count={}",
        report.host.logical_processor_count
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "power_policy={}",
        encode_value(&report.host.power_policy)
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "release_profile={}", report.host.release_profile)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "thread_affinity_pinned={}",
        report.host.thread_affinity_pinned
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if let Some(core) = report.host.pinned_logical_core {
        writeln!(output, "pinned_logical_core={core}")
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    writeln!(
        output,
        "second_process_ready={}",
        report.second_process_ready
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if let Some(reference_identity) = &report.second_process_reference_identity {
        writeln!(
            output,
            "second_process_reference_identity={reference_identity}"
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }

    for conversion in &report.conversions {
        writeln!(output, "[conversion={}]", conversion.direction.label())
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "sample_count={}", conversion.sample_count)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "iterations_per_sample={}",
            conversion.iterations_per_sample
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "input_digest={}", conversion.input_digest)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "output_digest={}", conversion.output_digest)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "read_bytes={}", conversion.read_bytes)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "write_bytes={}", conversion.write_bytes)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "peak_live_bytes={}", conversion.peak_live_bytes)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        write_summary_u64(
            &mut output,
            "latency_ns_per_call",
            &conversion.latency_ns_per_call,
        )?;
    }

    for measurement in &report.measurements {
        writeln!(
            output,
            "[measurement={}]",
            encode_value(&format!(
                "{}|{}",
                measurement.workload.label(),
                measurement.policy.label()
            ))
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "sample_count={}", measurement.sample_count)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "iterations_per_sample={}",
            measurement.iterations_per_sample
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "phase_count={}", measurement.phase_count)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "operations_per_call={}",
            measurement.operations_per_call
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "phase_orientations={}",
            join_phase_orientations(&measurement.phase_orientations)
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "warmup_output_digest={}",
            measurement.warmup_output_digest
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "retained_output_digest={}",
            measurement.retained_output_digest
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        write_summary_u64(
            &mut output,
            "preparation_ns_per_call",
            &measurement.preparation_ns_per_call,
        )?;
        write_summary_u64(
            &mut output,
            "conversion_ns_per_call",
            &measurement.conversion_ns_per_call,
        )?;
        write_summary_u64(
            &mut output,
            "total_latency_ns_per_call",
            &measurement.total_latency_ns_per_call,
        )?;
        write_summary_u64(
            &mut output,
            "total_latency_ns_per_operation",
            &measurement.total_latency_ns_per_operation,
        )?;
        write_exact_cost(&mut output, &measurement.exact_cost)?;
    }

    for oracle in &report.oracle_evaluations {
        writeln!(output, "[oracle={}]", oracle.workload.label())
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "phase_orientations={}",
            join_phase_orientations(&oracle.phase_orientations)
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "total_latency_ns_per_call_median={}",
            oracle.total_latency_ns_per_call_median
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "total_latency_ns_per_operation_median={}",
            oracle.total_latency_ns_per_operation_median
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "output_digest={}", oracle.output_digest)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        write_exact_cost(&mut output, &oracle.exact_cost)?;
    }

    writeln!(output, "[decision=global]").map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "matrix_complete={}",
        report.decision.matrix_complete
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "selected_bright_spot={}",
        report.decision.selected_bright_spot
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if let Some(reason) = &report.decision.hold_reason {
        writeln!(output, "hold_reason={}", encode_value(reason))
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    for density in &report.decision.per_density {
        writeln!(output, "[decision={}]", density.density.label())
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "row_lifecycle_selected_nondominated={}",
            density.row_lifecycle_selected_nondominated
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "plane_eligibility_selected_nondominated={}",
            density.plane_eligibility_selected_nondominated
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "phase_shift_strict_lengths={}",
            density
                .phase_shift_strict_lengths
                .iter()
                .map(usize::to_string)
                .collect::<Vec<_>>()
                .join(",")
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "loses_to_eager_dual_in_every_phase_shift={}",
            density.loses_to_eager_dual_in_every_phase_shift
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(
            output,
            "alternating_is_explicit_loss_or_tie={}",
            density.alternating_is_explicit_loss_or_tie
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        writeln!(output, "passes={}", density.passes)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }

    Ok(output)
}

fn write_exact_cost(
    output: &mut String,
    cost: &RowPlaneExecutionCost,
) -> Result<(), RowPlaneRuntimeError> {
    writeln!(output, "exact_phase_count={}", cost.phase_count)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_operations_per_call={}",
        cost.operations_per_call
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_row_operations={}", cost.row_operations)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_plane_operations={}", cost.plane_operations)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_conversion_count={}", cost.conversion_count)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_conversion_read_bytes={}",
        cost.conversion_read_bytes
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_conversion_write_bytes={}",
        cost.conversion_write_bytes
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_conversion_bytes={}", cost.conversion_bytes)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_derived_plane_masks={}",
        cost.derived_plane_masks
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_derived_row_reconstructions={}",
        cost.derived_row_reconstructions
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        output,
        "exact_coherent_counterpart_writes={}",
        cost.coherent_counterpart_writes
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_resident_bytes={}", cost.resident_bytes)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "exact_peak_live_bytes={}", cost.peak_live_bytes)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    Ok(())
}

fn build_workload_program(
    key: RowPlaneWorkloadKey,
) -> Result<WorkloadProgram, RowPlaneRuntimeError> {
    let initial_rows = initial_rows_for_density(key.density);
    let phases = match key.workload {
        RowPlaneRuntimeWorkload::RowLifecycle => {
            validate_support_length(key.phase_length, key.workload)?;
            vec![build_row_phase(key.density, key.phase_length)]
        }
        RowPlaneRuntimeWorkload::PlaneEligibility => {
            validate_support_length(key.phase_length, key.workload)?;
            vec![build_plane_phase(key.density, key.phase_length)]
        }
        RowPlaneRuntimeWorkload::PhaseShift => {
            validate_phase_shift_length(key.phase_length)?;
            vec![
                build_row_phase(key.density, key.phase_length),
                build_plane_phase(key.density, key.phase_length),
            ]
        }
        RowPlaneRuntimeWorkload::AlternatingFailure => {
            if key.phase_length != 1 {
                return Err(RowPlaneRuntimeError::InvalidPhaseLength {
                    workload: key.workload,
                    phase_length: key.phase_length,
                });
            }
            let mut phases = Vec::with_capacity(ALTERNATING_PHASE_COUNT);
            for _ in 0..(ALTERNATING_PHASE_COUNT / 2) {
                phases.push(build_row_phase(key.density, 1));
                phases.push(build_plane_phase(key.density, 1));
            }
            phases
        }
    };
    Ok(WorkloadProgram {
        key,
        initial_rows,
        phases,
    })
}

fn build_row_phase(density: RowPlaneRuntimeDensity, phase_length: usize) -> WorkloadPhase {
    let operations = (0..phase_length)
        .map(|step| WorkloadOperation::RowClaim {
            item: row_item_for_step(density, step),
        })
        .collect::<Vec<_>>();
    WorkloadPhase {
        operations,
        selector_features: RowPlanePhaseSelectorFeatures {
            row_operation_count: u64::try_from(phase_length).unwrap_or(u64::MAX),
            plane_operation_count: 0,
        },
    }
}

fn build_plane_phase(density: RowPlaneRuntimeDensity, phase_length: usize) -> WorkloadPhase {
    let operations = (0..phase_length)
        .map(|step| WorkloadOperation::PlaneClaim {
            selected_mask: selection_mask_for_step(density, step),
        })
        .collect::<Vec<_>>();
    WorkloadPhase {
        operations,
        selector_features: RowPlanePhaseSelectorFeatures {
            row_operation_count: 0,
            plane_operation_count: u64::try_from(phase_length).unwrap_or(u64::MAX),
        },
    }
}

fn validate_support_length(
    phase_length: usize,
    workload: RowPlaneRuntimeWorkload,
) -> Result<(), RowPlaneRuntimeError> {
    if SUPPORT_LENGTHS.contains(&phase_length) {
        Ok(())
    } else {
        Err(RowPlaneRuntimeError::InvalidPhaseLength {
            workload,
            phase_length,
        })
    }
}

fn validate_phase_shift_length(phase_length: usize) -> Result<(), RowPlaneRuntimeError> {
    if PRIMARY_PHASE_SHIFT_LENGTHS.contains(&phase_length) {
        Ok(())
    } else {
        Err(RowPlaneRuntimeError::InvalidPhaseLength {
            workload: RowPlaneRuntimeWorkload::PhaseShift,
            phase_length,
        })
    }
}

fn initial_rows_for_density(density: RowPlaneRuntimeDensity) -> PackedNibbleState {
    let mut rows = PackedNibbleState::new([0_u8; ROW_PLANE_RUNTIME_ROW_BYTES]);
    rows.set_item_value(BLOCKED_ITEM, DIM_PRESENT | DIM_FAILED);
    rows.set_item_value(BLOCKED_ITEM - 1, DIM_PRESENT | DIM_CLAIMED);
    for item in 0..(ROW_PLANE_RUNTIME_ITEMS - 2) {
        let state = if permutation_126(item, density.seed()) < density.active_items() {
            DIM_PRESENT
        } else {
            match permutation_126(item, density.seed() + 17) % 3 {
                0 => DIM_PRESENT | DIM_CLAIMED,
                1 => DIM_PRESENT | DIM_COMPLETE,
                _ => DIM_PRESENT | DIM_FAILED,
            }
        };
        rows.set_item_value(item, state);
    }
    rows
}

fn row_item_for_step(density: RowPlaneRuntimeDensity, step: usize) -> usize {
    if step == 0 {
        BLOCKED_ITEM
    } else {
        permutation_126(step - 1, density.seed() + 41)
    }
}

fn selection_mask_for_step(density: RowPlaneRuntimeDensity, step: usize) -> u128 {
    if step == 0 {
        return 1_u128 << BLOCKED_ITEM;
    }
    let threshold = density.selection_items();
    let offset = step
        .checked_mul(19)
        .and_then(|value| value.checked_add(density.seed()))
        .unwrap_or(step);
    let mut mask = 0_u128;
    for item in 0..ROW_PLANE_RUNTIME_ITEMS {
        if permutation_128(item, offset) < threshold {
            mask |= 1_u128 << item;
        }
    }
    mask
}

fn permutation_126(index: usize, offset: usize) -> usize {
    (index * 5 + offset) % 126
}

fn permutation_128(index: usize, offset: usize) -> usize {
    (index * 73 + offset) & 127
}

fn phase_orientations_for_policy(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
) -> Vec<RowPlanePhaseOrientation> {
    if let Some(choice) = policy.phase_choice() {
        vec![choice; program.phases.len()]
    } else {
        program
            .phases
            .iter()
            .map(|phase| phase.selector_features.selected_orientation())
            .collect()
    }
}

fn execute_with_program(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    phase_orientations: &[RowPlanePhaseOrientation],
    timing: &mut TimingObserver,
    measure_conversions: bool,
) -> Result<RowPlaneExecutionTrace, RowPlaneRuntimeError> {
    let first = phase_orientations
        .first()
        .copied()
        .unwrap_or(RowPlanePhaseOrientation::Row);
    let storage = initial_storage(program.initial_rows, first);
    execute_with_storage(
        program,
        policy,
        phase_orientations,
        storage,
        timing,
        measure_conversions,
    )
}

fn execute_with_storage(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    phase_orientations: &[RowPlanePhaseOrientation],
    mut storage: RuntimeStorage,
    timing: &mut TimingObserver,
    measure_conversions: bool,
) -> Result<RowPlaneExecutionTrace, RowPlaneRuntimeError> {
    let mut cost = RowPlaneExecutionCost {
        phase_count: program.phases.len(),
        operations_per_call: program
            .phases
            .iter()
            .map(|phase| phase.operations.len())
            .sum(),
        resident_bytes: 0,
        peak_live_bytes: 0,
        ..RowPlaneExecutionCost::default()
    };
    let mut eager_coherence_checks = 0;
    cost.resident_bytes = storage.resident_bytes();
    cost.peak_live_bytes = storage.resident_bytes();

    for (phase_index, (phase, desired)) in program.phases.iter().zip(phase_orientations).enumerate()
    {
        storage = convert_storage(storage, *desired, &mut cost, timing, measure_conversions);
        cost.resident_bytes = cost.resident_bytes.max(storage.resident_bytes());
        cost.peak_live_bytes = cost.peak_live_bytes.max(storage.resident_bytes());
        execute_phase(&mut storage, phase, &mut cost);
        if let RuntimeStorage::Dual(dual) = storage {
            eager_coherence_checks += 1;
            if !dual.is_coherent() {
                return Err(RowPlaneRuntimeError::CoherenceViolation { phase: phase_index });
            }
        }
    }

    let final_rows = match storage {
        RuntimeStorage::Rows(rows) => rows,
        RuntimeStorage::Planes(planes) => planes_to_rows(planes).0,
        RuntimeStorage::Dual(dual) => dual.rows,
    };
    Ok(RowPlaneExecutionTrace {
        workload: program.key,
        policy,
        phase_orientations: phase_orientations.to_vec(),
        final_rows,
        output_digest: final_rows.digest_hex(),
        cost,
        setup_conversion_excluded: true,
        result_conversion_excluded: true,
        verification_checks_excluded: true,
        eager_coherence_checks,
    })
}

fn initial_storage(
    rows: PackedNibbleState,
    orientation: RowPlanePhaseOrientation,
) -> RuntimeStorage {
    match orientation {
        RowPlanePhaseOrientation::Row => RuntimeStorage::Rows(rows),
        RowPlanePhaseOrientation::Plane => RuntimeStorage::Planes(rows_to_planes(rows).0),
        RowPlanePhaseOrientation::Dual => RuntimeStorage::Dual(EagerDualState::from_rows(rows)),
    }
}

fn convert_storage(
    storage: RuntimeStorage,
    desired: RowPlanePhaseOrientation,
    cost: &mut RowPlaneExecutionCost,
    timing: &mut TimingObserver,
    measure_conversions: bool,
) -> RuntimeStorage {
    match (storage, desired) {
        (RuntimeStorage::Rows(_), RowPlanePhaseOrientation::Row)
        | (RuntimeStorage::Planes(_), RowPlanePhaseOrientation::Plane)
        | (RuntimeStorage::Dual(_), RowPlanePhaseOrientation::Dual) => storage,
        (RuntimeStorage::Rows(rows), RowPlanePhaseOrientation::Plane) => {
            let started = Instant::now();
            let (planes, footprint) = rows_to_planes(rows);
            if measure_conversions {
                timing.conversion_ns += started.elapsed().as_nanos();
            }
            account_conversion(cost, footprint);
            RuntimeStorage::Planes(planes)
        }
        (RuntimeStorage::Planes(planes), RowPlanePhaseOrientation::Row) => {
            let started = Instant::now();
            let (rows, footprint) = planes_to_rows(planes);
            if measure_conversions {
                timing.conversion_ns += started.elapsed().as_nanos();
            }
            account_conversion(cost, footprint);
            RuntimeStorage::Rows(rows)
        }
        (RuntimeStorage::Rows(rows), RowPlanePhaseOrientation::Dual) => {
            let started = Instant::now();
            let (planes, footprint) = rows_to_planes(rows);
            if measure_conversions {
                timing.conversion_ns += started.elapsed().as_nanos();
            }
            account_conversion(cost, footprint);
            RuntimeStorage::Dual(EagerDualState { rows, planes })
        }
        (RuntimeStorage::Planes(planes), RowPlanePhaseOrientation::Dual) => {
            let started = Instant::now();
            let dual = EagerDualState::from_planes(planes);
            let footprint = RowPlaneConversionFootprint {
                read_bytes: ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
                write_bytes: ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES,
                peak_live_bytes: ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES,
            };
            if measure_conversions {
                timing.conversion_ns += started.elapsed().as_nanos();
            }
            account_conversion(cost, footprint);
            RuntimeStorage::Dual(dual)
        }
        (RuntimeStorage::Dual(dual), RowPlanePhaseOrientation::Row) => {
            RuntimeStorage::Rows(dual.rows)
        }
        (RuntimeStorage::Dual(dual), RowPlanePhaseOrientation::Plane) => {
            RuntimeStorage::Planes(dual.planes)
        }
    }
}

fn account_conversion(cost: &mut RowPlaneExecutionCost, footprint: RowPlaneConversionFootprint) {
    cost.conversion_count += 1;
    cost.conversion_read_bytes += footprint.read_bytes;
    cost.conversion_write_bytes += footprint.write_bytes;
    cost.conversion_bytes += footprint.read_bytes + footprint.write_bytes;
    cost.peak_live_bytes = cost.peak_live_bytes.max(footprint.peak_live_bytes);
}

fn execute_phase(
    storage: &mut RuntimeStorage,
    phase: &WorkloadPhase,
    cost: &mut RowPlaneExecutionCost,
) {
    match storage {
        RuntimeStorage::Rows(rows) => execute_phase_rows(rows, phase, cost),
        RuntimeStorage::Planes(planes) => execute_phase_planes(planes, phase, cost),
        RuntimeStorage::Dual(dual) => execute_phase_dual(dual, phase, cost),
    }
}

fn execute_phase_rows(
    rows: &mut PackedNibbleState,
    phase: &WorkloadPhase,
    cost: &mut RowPlaneExecutionCost,
) {
    for operation in &phase.operations {
        match operation {
            WorkloadOperation::RowClaim { item } => {
                cost.row_operations += 1;
                claim_row_item(rows, *item);
            }
            WorkloadOperation::PlaneClaim { selected_mask } => {
                cost.plane_operations += 1;
                cost.derived_plane_masks += 1;
                claim_plane_from_rows(rows, *selected_mask);
            }
        }
    }
}

fn execute_phase_planes(
    planes: &mut BitPlaneState,
    phase: &WorkloadPhase,
    cost: &mut RowPlaneExecutionCost,
) {
    for operation in &phase.operations {
        match operation {
            WorkloadOperation::RowClaim { item } => {
                cost.row_operations += 1;
                cost.derived_row_reconstructions += 1;
                claim_row_item_from_planes(planes, *item);
            }
            WorkloadOperation::PlaneClaim { selected_mask } => {
                cost.plane_operations += 1;
                claim_plane_from_planes(planes, *selected_mask);
            }
        }
    }
}

fn execute_phase_dual(
    dual: &mut EagerDualState,
    phase: &WorkloadPhase,
    cost: &mut RowPlaneExecutionCost,
) {
    for operation in &phase.operations {
        match operation {
            WorkloadOperation::RowClaim { item } => {
                cost.row_operations += 1;
                if claim_row_item(&mut dual.rows, *item) {
                    dual.planes.set_plane_bit(1, *item, true);
                    cost.coherent_counterpart_writes += 1;
                }
            }
            WorkloadOperation::PlaneClaim { selected_mask } => {
                cost.plane_operations += 1;
                let changed = claim_plane_from_planes(&mut dual.planes, *selected_mask);
                let mut mask = changed;
                while mask != 0 {
                    let item = mask.trailing_zeros() as usize;
                    dual.rows
                        .set_item_value(item, dual.rows.item_value(item) | DIM_CLAIMED);
                    cost.coherent_counterpart_writes += 1;
                    mask &= mask - 1;
                }
            }
        }
    }
}

fn claim_row_item(rows: &mut PackedNibbleState, item: usize) -> bool {
    let value = rows.item_value(item);
    if is_eligible(value) {
        rows.set_item_value(item, value | DIM_CLAIMED);
        true
    } else {
        false
    }
}

fn claim_plane_from_rows(rows: &mut PackedNibbleState, selected_mask: u128) -> u128 {
    let mut claimed = 0_u128;
    for byte_index in 0..ROW_PLANE_RUNTIME_ROW_BYTES {
        let byte = rows.bytes[byte_index];
        let low = byte & 0x0f;
        let high = byte >> 4;
        let low_item = byte_index * 2;
        let high_item = low_item + 1;
        let low_selected = (selected_mask >> low_item) & 1 != 0;
        let high_selected = (selected_mask >> high_item) & 1 != 0;
        let low_claim = low_selected && is_eligible(low);
        let high_claim = high_selected && is_eligible(high);
        let mut next = byte;
        if low_claim {
            next |= DIM_CLAIMED;
            claimed |= 1_u128 << low_item;
        }
        if high_claim {
            next |= DIM_CLAIMED << 4;
            claimed |= 1_u128 << high_item;
        }
        rows.bytes[byte_index] = next;
    }
    claimed
}

fn claim_row_item_from_planes(planes: &mut BitPlaneState, item: usize) -> bool {
    let value = planes.row_value(item);
    if is_eligible(value) {
        planes.planes[1] |= 1_u128 << item;
        true
    } else {
        false
    }
}

fn claim_plane_from_planes(planes: &mut BitPlaneState, selected_mask: u128) -> u128 {
    let claimed = selected_mask
        & planes.planes[0]
        & !(planes.planes[1] | planes.planes[2] | planes.planes[3]);
    planes.planes[1] |= claimed;
    claimed
}

const fn is_eligible(value: u8) -> bool {
    value & DIM_PRESENT != 0 && value & (DIM_CLAIMED | DIM_COMPLETE | DIM_FAILED) == 0
}

pub fn rows_to_planes(rows: PackedNibbleState) -> (BitPlaneState, RowPlaneConversionFootprint) {
    let mut planes = [0_u128; ROW_PLANE_RUNTIME_DIMENSIONS];
    for byte_index in 0..ROW_PLANE_RUNTIME_ROW_BYTES {
        let byte = rows.bytes[byte_index];
        let low = byte & 0x0f;
        let high = byte >> 4;
        let low_item = byte_index * 2;
        let high_item = low_item + 1;
        planes[0] |= u128::from(low & 0b0001 != 0) << low_item;
        planes[0] |= u128::from(high & 0b0001 != 0) << high_item;
        planes[1] |= u128::from(low & 0b0010 != 0) << low_item;
        planes[1] |= u128::from(high & 0b0010 != 0) << high_item;
        planes[2] |= u128::from(low & 0b0100 != 0) << low_item;
        planes[2] |= u128::from(high & 0b0100 != 0) << high_item;
        planes[3] |= u128::from(low & 0b1000 != 0) << low_item;
        planes[3] |= u128::from(high & 0b1000 != 0) << high_item;
    }
    (
        BitPlaneState::new(planes),
        RowPlaneConversionFootprint {
            read_bytes: ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
            write_bytes: ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES,
            peak_live_bytes: ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES,
        },
    )
}

pub fn planes_to_rows(planes: BitPlaneState) -> (PackedNibbleState, RowPlaneConversionFootprint) {
    let mut rows = PackedNibbleState::new([0_u8; ROW_PLANE_RUNTIME_ROW_BYTES]);
    for item in 0..ROW_PLANE_RUNTIME_ITEMS {
        rows.set_item_value(item, planes.row_value(item));
    }
    (
        rows,
        RowPlaneConversionFootprint {
            read_bytes: ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
            write_bytes: ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES,
            peak_live_bytes: ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES,
        },
    )
}

fn measure_policy(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    mode: RowPlaneRuntimeMode,
) -> Result<RowPlanePolicyMeasurement, RowPlaneRuntimeError> {
    let phase_orientations = phase_orientations_for_policy(program, policy);
    let warmup = run_timed_trace(program, policy, &phase_orientations)?;
    let iterations_per_sample = calibrate_workload_iterations(
        program,
        policy,
        &phase_orientations,
        mode.target_sample_ns(),
    )?;
    let mut preparation = Vec::with_capacity(mode.sample_count());
    let mut conversion = Vec::with_capacity(mode.sample_count());
    let mut total_per_call = Vec::with_capacity(mode.sample_count());
    let mut total_per_operation = Vec::with_capacity(mode.sample_count());
    let mut retained_output_digest = String::new();
    for _ in 0..mode.sample_count() {
        let sample =
            run_timed_iterations(program, policy, &phase_orientations, iterations_per_sample)?;
        retained_output_digest = sample.trace.output_digest.clone();
        preparation.push(0);
        conversion.push(normalize_ns_per_unit(
            sample.timing.conversion_ns,
            iterations_per_sample,
        )?);
        total_per_call.push(normalize_ns_per_unit(
            sample.timing.total_latency_ns,
            iterations_per_sample,
        )?);
        total_per_operation.push(normalize_ns_per_unit(
            sample.timing.total_latency_ns,
            iterations_per_sample
                .checked_mul(sample.trace.cost.operations_per_call)
                .ok_or(RowPlaneRuntimeError::ArithmeticOverflow(
                    "operations per sample",
                ))?,
        )?);
    }
    Ok(RowPlanePolicyMeasurement {
        workload: program.key,
        policy,
        sample_count: mode.sample_count(),
        iterations_per_sample,
        phase_count: warmup.trace.cost.phase_count,
        operations_per_call: warmup.trace.cost.operations_per_call,
        phase_orientations,
        preparation_ns_per_call: summarize_u64(&preparation)?,
        conversion_ns_per_call: summarize_u64(&conversion)?,
        total_latency_ns_per_call: summarize_u64(&total_per_call)?,
        total_latency_ns_per_operation: summarize_u64(&total_per_operation)?,
        exact_cost: warmup.trace.cost,
        warmup_output_digest: warmup.trace.output_digest,
        retained_output_digest,
    })
}

struct TimedExecution {
    trace: RowPlaneExecutionTrace,
    timing: TimedTraceSummary,
}

fn run_timed_trace(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    phase_orientations: &[RowPlanePhaseOrientation],
) -> Result<TimedExecution, RowPlaneRuntimeError> {
    run_timed_iterations(program, policy, phase_orientations, 1)
}

fn run_timed_iterations(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    phase_orientations: &[RowPlanePhaseOrientation],
    iterations: usize,
) -> Result<TimedExecution, RowPlaneRuntimeError> {
    let mut total_latency = 0_u128;
    let mut conversion_latency = 0_u128;
    let mut trace = None::<RowPlaneExecutionTrace>;
    let mut observable = 0_u64;
    for _ in 0..iterations {
        let first = phase_orientations
            .first()
            .copied()
            .unwrap_or(RowPlanePhaseOrientation::Row);
        let storage = initial_storage(program.initial_rows, first);
        let mut timing = TimingObserver::default();
        let started = Instant::now();
        let current_trace = execute_with_storage(
            program,
            policy,
            phase_orientations,
            storage,
            &mut timing,
            true,
        )?;
        total_latency += started.elapsed().as_nanos();
        conversion_latency += timing.conversion_ns;
        observable = observable
            .wrapping_add(u64::from(current_trace.final_rows.bytes()[0]))
            .wrapping_add(u64::from(
                current_trace.final_rows.bytes()[ROW_PLANE_RUNTIME_ROW_BYTES - 1],
            ));
        trace = Some(current_trace);
    }
    black_box(observable);
    Ok(TimedExecution {
        trace: trace.ok_or(RowPlaneRuntimeError::BenchmarkRejected)?,
        timing: TimedTraceSummary {
            total_latency_ns: duration_ns(total_latency)?,
            conversion_ns: duration_ns(conversion_latency)?,
        },
    })
}

fn calibrate_workload_iterations(
    program: &WorkloadProgram,
    policy: RowPlaneRuntimePolicy,
    phase_orientations: &[RowPlanePhaseOrientation],
    target_sample_ns: u64,
) -> Result<usize, RowPlaneRuntimeError> {
    let calibration_target_ns = calibration_target_ns(target_sample_ns)?;
    let mut iterations = 1_usize;
    loop {
        let sample = run_timed_iterations(program, policy, phase_orientations, iterations)?;
        if sample.timing.total_latency_ns >= calibration_target_ns {
            return Ok(iterations);
        }
        iterations = next_calibration_iterations(
            sample.timing.total_latency_ns,
            calibration_target_ns,
            iterations,
        )?;
    }
}

fn measure_conversion(
    direction: RowPlaneConversionDirection,
    rows: PackedNibbleState,
    planes: BitPlaneState,
    mode: RowPlaneRuntimeMode,
) -> Result<RowPlaneConversionMeasurement, RowPlaneRuntimeError> {
    let _warmup_output = match direction {
        RowPlaneConversionDirection::RowsToPlanes => rows_to_planes(rows).0.digest_hex(),
        RowPlaneConversionDirection::PlanesToRows => planes_to_rows(planes).0.digest_hex(),
    };
    let iterations_per_sample =
        calibrate_conversion_iterations(direction, rows, planes, mode.target_sample_ns())?;
    let mut samples = Vec::with_capacity(mode.sample_count());
    let mut retained_output = String::new();
    for _ in 0..mode.sample_count() {
        let sample = run_conversion_iterations(direction, rows, planes, iterations_per_sample)?;
        retained_output = sample.output_digest;
        samples.push(normalize_ns_per_unit(
            sample.total_latency_ns,
            iterations_per_sample,
        )?);
    }
    Ok(RowPlaneConversionMeasurement {
        direction,
        sample_count: mode.sample_count(),
        iterations_per_sample,
        input_digest: match direction {
            RowPlaneConversionDirection::RowsToPlanes => rows.digest_hex(),
            RowPlaneConversionDirection::PlanesToRows => planes.digest_hex(),
        },
        output_digest: retained_output.clone(),
        read_bytes: ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
        write_bytes: ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES,
        peak_live_bytes: ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES,
        latency_ns_per_call: summarize_u64(&samples)?,
    })
}

struct TimedConversion {
    total_latency_ns: u64,
    output_digest: String,
}

fn run_conversion_iterations(
    direction: RowPlaneConversionDirection,
    rows: PackedNibbleState,
    planes: BitPlaneState,
    iterations: usize,
) -> Result<TimedConversion, RowPlaneRuntimeError> {
    let mut total_latency = 0_u128;
    let mut output_digest = String::new();
    let mut observable = 0_u64;
    for _ in 0..iterations {
        let started = Instant::now();
        match direction {
            RowPlaneConversionDirection::RowsToPlanes => {
                let (output, _) = rows_to_planes(rows);
                output_digest = output.digest_hex();
                observable = observable.wrapping_add(output.planes()[0] as u64);
            }
            RowPlaneConversionDirection::PlanesToRows => {
                let (output, _) = planes_to_rows(planes);
                output_digest = output.digest_hex();
                observable = observable.wrapping_add(u64::from(output.bytes()[0]));
            }
        }
        total_latency += started.elapsed().as_nanos();
    }
    black_box(observable);
    Ok(TimedConversion {
        total_latency_ns: duration_ns(total_latency)?,
        output_digest,
    })
}

fn calibrate_conversion_iterations(
    direction: RowPlaneConversionDirection,
    rows: PackedNibbleState,
    planes: BitPlaneState,
    target_sample_ns: u64,
) -> Result<usize, RowPlaneRuntimeError> {
    let calibration_target_ns = calibration_target_ns(target_sample_ns)?;
    let mut iterations = 1_usize;
    loop {
        let sample = run_conversion_iterations(direction, rows, planes, iterations)?;
        if sample.total_latency_ns >= calibration_target_ns {
            return Ok(iterations);
        }
        iterations = next_calibration_iterations(
            sample.total_latency_ns,
            calibration_target_ns,
            iterations,
        )?;
    }
}

fn calibration_target_ns(target_sample_ns: u64) -> Result<u64, RowPlaneRuntimeError> {
    target_sample_ns
        .checked_mul(CALIBRATION_HEADROOM_NUMERATOR)
        .and_then(|value| value.checked_div(CALIBRATION_HEADROOM_DENOMINATOR))
        .ok_or(RowPlaneRuntimeError::ArithmeticOverflow(
            "calibration target",
        ))
}

fn compute_oracle_evaluations(
    mode: RowPlaneRuntimeMode,
    measurements: &[RowPlanePolicyMeasurement],
    conversions: &[RowPlaneConversionMeasurement],
) -> Result<Vec<RowPlaneOracleEvaluation>, RowPlaneRuntimeError> {
    let measurement_map = measurements
        .iter()
        .map(|measurement| {
            (
                (measurement.workload, measurement.policy),
                measurement.clone(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let conversion_map = conversions
        .iter()
        .map(|measurement| (measurement.direction, measurement.clone()))
        .collect::<BTreeMap<_, _>>();
    let mut evaluations = Vec::new();
    for key in row_plane_workload_matrix(mode) {
        let phase_templates = oracle_phase_templates(key);
        let evaluation =
            compute_oracle_for_key(key, &phase_templates, &measurement_map, &conversion_map)?;
        evaluations.push(evaluation);
    }
    Ok(evaluations)
}

#[derive(Clone, Copy)]
enum PhaseTemplate {
    Row { length: usize },
    Plane { length: usize },
}

fn oracle_phase_templates(key: RowPlaneWorkloadKey) -> Vec<PhaseTemplate> {
    match key.workload {
        RowPlaneRuntimeWorkload::RowLifecycle => vec![PhaseTemplate::Row {
            length: key.phase_length,
        }],
        RowPlaneRuntimeWorkload::PlaneEligibility => vec![PhaseTemplate::Plane {
            length: key.phase_length,
        }],
        RowPlaneRuntimeWorkload::PhaseShift => vec![
            PhaseTemplate::Row {
                length: key.phase_length,
            },
            PhaseTemplate::Plane {
                length: key.phase_length,
            },
        ],
        RowPlaneRuntimeWorkload::AlternatingFailure => {
            let mut phases = Vec::with_capacity(ALTERNATING_PHASE_COUNT);
            for _ in 0..(ALTERNATING_PHASE_COUNT / 2) {
                phases.push(PhaseTemplate::Row { length: 1 });
                phases.push(PhaseTemplate::Plane { length: 1 });
            }
            phases
        }
    }
}

#[derive(Clone)]
struct OraclePathState {
    latency_ns_per_call: u128,
    exact_cost: RowPlaneExecutionCost,
    orientations: Vec<RowPlanePhaseOrientation>,
    output_digest: String,
}

fn compute_oracle_for_key(
    key: RowPlaneWorkloadKey,
    phase_templates: &[PhaseTemplate],
    measurements: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
    conversions: &BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
) -> Result<RowPlaneOracleEvaluation, RowPlaneRuntimeError> {
    let mut states = BTreeMap::new();
    for orientation in [
        RowPlanePhaseOrientation::Row,
        RowPlanePhaseOrientation::Plane,
        RowPlanePhaseOrientation::Dual,
    ] {
        let phase_measurement =
            oracle_phase_measurement(key.density, phase_templates[0], orientation, measurements)?;
        states.insert(
            orientation,
            OraclePathState {
                latency_ns_per_call: u128::from(phase_measurement.total_latency_ns_per_call.median),
                exact_cost: phase_measurement.exact_cost,
                orientations: vec![orientation],
                output_digest: phase_measurement.retained_output_digest.clone(),
            },
        );
    }
    for phase in phase_templates.iter().skip(1) {
        let mut next = BTreeMap::new();
        for orientation in [
            RowPlanePhaseOrientation::Row,
            RowPlanePhaseOrientation::Plane,
            RowPlanePhaseOrientation::Dual,
        ] {
            let phase_measurement =
                oracle_phase_measurement(key.density, *phase, orientation, measurements)?;
            let mut best = None::<OraclePathState>;
            for (previous_orientation, previous) in &states {
                let mut candidate = previous.clone();
                apply_oracle_transition(
                    *previous_orientation,
                    orientation,
                    &mut candidate,
                    conversions,
                )?;
                candidate.latency_ns_per_call = candidate
                    .latency_ns_per_call
                    .checked_add(u128::from(
                        phase_measurement.total_latency_ns_per_call.median,
                    ))
                    .ok_or(RowPlaneRuntimeError::ArithmeticOverflow("oracle latency"))?;
                candidate.exact_cost =
                    combine_exact_cost(candidate.exact_cost, phase_measurement.exact_cost);
                candidate.orientations.push(orientation);
                candidate.output_digest = phase_measurement.retained_output_digest.clone();
                if best
                    .as_ref()
                    .is_none_or(|current| oracle_candidate_better(&candidate, current))
                {
                    best = Some(candidate);
                }
            }
            next.insert(
                orientation,
                best.ok_or(RowPlaneRuntimeError::BenchmarkRejected)?,
            );
        }
        states = next;
    }
    let best = states
        .into_values()
        .min_by(|left, right| oracle_compare(left, right))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    let total_operations = best.exact_cost.operations_per_call.max(1);
    Ok(RowPlaneOracleEvaluation {
        workload: key,
        phase_orientations: best.orientations,
        total_latency_ns_per_call_median: duration_ns(best.latency_ns_per_call)?,
        total_latency_ns_per_operation_median: normalize_ns_per_unit(
            duration_ns(best.latency_ns_per_call)?,
            total_operations,
        )?,
        output_digest: best.output_digest,
        exact_cost: best.exact_cost,
    })
}

fn oracle_phase_measurement(
    density: RowPlaneRuntimeDensity,
    phase: PhaseTemplate,
    orientation: RowPlanePhaseOrientation,
    measurements: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<&RowPlanePolicyMeasurement, RowPlaneRuntimeError> {
    let key = match phase {
        PhaseTemplate::Row { length } => RowPlaneWorkloadKey {
            density,
            workload: RowPlaneRuntimeWorkload::RowLifecycle,
            phase_length: length,
        },
        PhaseTemplate::Plane { length } => RowPlaneWorkloadKey {
            density,
            workload: RowPlaneRuntimeWorkload::PlaneEligibility,
            phase_length: length,
        },
    };
    let policy = match orientation {
        RowPlanePhaseOrientation::Row => RowPlaneRuntimePolicy::FixedRow,
        RowPlanePhaseOrientation::Plane => RowPlaneRuntimePolicy::FixedPlane,
        RowPlanePhaseOrientation::Dual => RowPlaneRuntimePolicy::EagerDual,
    };
    measurements
        .get(&(key, policy))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)
}

fn apply_oracle_transition(
    previous: RowPlanePhaseOrientation,
    next: RowPlanePhaseOrientation,
    state: &mut OraclePathState,
    conversions: &BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
) -> Result<(), RowPlaneRuntimeError> {
    match (previous, next) {
        (RowPlanePhaseOrientation::Row, RowPlanePhaseOrientation::Plane)
        | (RowPlanePhaseOrientation::Row, RowPlanePhaseOrientation::Dual) => {
            let conversion = conversions
                .get(&RowPlaneConversionDirection::RowsToPlanes)
                .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
            state.latency_ns_per_call = state
                .latency_ns_per_call
                .checked_add(u128::from(conversion.latency_ns_per_call.median))
                .ok_or(RowPlaneRuntimeError::ArithmeticOverflow(
                    "oracle conversion latency",
                ))?;
            state.exact_cost.conversion_count += 1;
            state.exact_cost.conversion_read_bytes += conversion.read_bytes;
            state.exact_cost.conversion_write_bytes += conversion.write_bytes;
            state.exact_cost.conversion_bytes += conversion.read_bytes + conversion.write_bytes;
            state.exact_cost.peak_live_bytes = state
                .exact_cost
                .peak_live_bytes
                .max(conversion.peak_live_bytes);
        }
        (RowPlanePhaseOrientation::Plane, RowPlanePhaseOrientation::Row)
        | (RowPlanePhaseOrientation::Plane, RowPlanePhaseOrientation::Dual) => {
            let conversion = conversions
                .get(&RowPlaneConversionDirection::PlanesToRows)
                .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
            state.latency_ns_per_call = state
                .latency_ns_per_call
                .checked_add(u128::from(conversion.latency_ns_per_call.median))
                .ok_or(RowPlaneRuntimeError::ArithmeticOverflow(
                    "oracle conversion latency",
                ))?;
            state.exact_cost.conversion_count += 1;
            state.exact_cost.conversion_read_bytes += conversion.read_bytes;
            state.exact_cost.conversion_write_bytes += conversion.write_bytes;
            state.exact_cost.conversion_bytes += conversion.read_bytes + conversion.write_bytes;
            state.exact_cost.peak_live_bytes = state
                .exact_cost
                .peak_live_bytes
                .max(conversion.peak_live_bytes);
        }
        _ => {}
    }
    Ok(())
}

fn combine_exact_cost(
    left: RowPlaneExecutionCost,
    right: RowPlaneExecutionCost,
) -> RowPlaneExecutionCost {
    RowPlaneExecutionCost {
        phase_count: left.phase_count + right.phase_count,
        operations_per_call: left.operations_per_call + right.operations_per_call,
        row_operations: left.row_operations + right.row_operations,
        plane_operations: left.plane_operations + right.plane_operations,
        conversion_count: left.conversion_count + right.conversion_count,
        conversion_read_bytes: left.conversion_read_bytes + right.conversion_read_bytes,
        conversion_write_bytes: left.conversion_write_bytes + right.conversion_write_bytes,
        conversion_bytes: left.conversion_bytes + right.conversion_bytes,
        derived_plane_masks: left.derived_plane_masks + right.derived_plane_masks,
        derived_row_reconstructions: left.derived_row_reconstructions
            + right.derived_row_reconstructions,
        coherent_counterpart_writes: left.coherent_counterpart_writes
            + right.coherent_counterpart_writes,
        resident_bytes: left.resident_bytes.max(right.resident_bytes),
        peak_live_bytes: left.peak_live_bytes.max(right.peak_live_bytes),
    }
}

fn oracle_candidate_better(left: &OraclePathState, right: &OraclePathState) -> bool {
    oracle_compare(left, right).is_lt()
}

fn oracle_compare(left: &OraclePathState, right: &OraclePathState) -> std::cmp::Ordering {
    left.latency_ns_per_call
        .cmp(&right.latency_ns_per_call)
        .then(
            left.exact_cost
                .resident_bytes
                .cmp(&right.exact_cost.resident_bytes),
        )
        .then(
            left.exact_cost
                .peak_live_bytes
                .cmp(&right.exact_cost.peak_live_bytes),
        )
        .then(
            left.exact_cost
                .conversion_bytes
                .cmp(&right.exact_cost.conversion_bytes),
        )
        .then(
            join_phase_orientations(&left.orientations)
                .cmp(&join_phase_orientations(&right.orientations)),
        )
}

fn compute_bright_spot_decision(
    mode: RowPlaneRuntimeMode,
    measurements: &[RowPlanePolicyMeasurement],
) -> Result<RowPlaneBrightSpotDecision, RowPlaneRuntimeError> {
    let measurement_map = measurements
        .iter()
        .map(|measurement| {
            (
                (measurement.workload, measurement.policy),
                measurement.clone(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let matrix_complete = mode == RowPlaneRuntimeMode::AcceptedRelease
        && row_plane_workload_matrix(RowPlaneRuntimeMode::AcceptedRelease)
            .iter()
            .all(|key| {
                RowPlaneRuntimePolicy::MEASURED
                    .iter()
                    .all(|policy| measurement_map.contains_key(&(*key, *policy)))
            });
    if !matrix_complete {
        return Ok(RowPlaneBrightSpotDecision {
            matrix_complete: false,
            selected_bright_spot: false,
            hold_reason: Some("the quick diagnostic matrix is intentionally partial".to_owned()),
            per_density: Vec::new(),
        });
    }

    let mut per_density = Vec::new();
    for density in RowPlaneRuntimeDensity::ALL {
        let row_key = RowPlaneWorkloadKey {
            density,
            workload: RowPlaneRuntimeWorkload::RowLifecycle,
            phase_length: PRIMARY_ROW_PLANE_LENGTH,
        };
        let plane_key = RowPlaneWorkloadKey {
            density,
            workload: RowPlaneRuntimeWorkload::PlaneEligibility,
            phase_length: PRIMARY_ROW_PLANE_LENGTH,
        };
        let row_selected_nondominated = selected_nondominated(row_key, &measurement_map)?;
        let plane_selected_nondominated = selected_nondominated(plane_key, &measurement_map)?;
        let mut strict_lengths = Vec::new();
        let mut eager_dual_losses = 0_usize;
        for phase_length in PRIMARY_PHASE_SHIFT_LENGTHS {
            let key = RowPlaneWorkloadKey {
                density,
                workload: RowPlaneRuntimeWorkload::PhaseShift,
                phase_length,
            };
            if selected_dominates_fixed_layouts(key, &measurement_map)? {
                strict_lengths.push(phase_length);
            }
            let eager = measurement_map
                .get(&(key, RowPlaneRuntimePolicy::EagerDual))
                .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
            let selected = measurement_map
                .get(&(key, RowPlaneRuntimePolicy::Selected))
                .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
            if row_plane_measurement_dominates(eager, selected)? {
                eager_dual_losses += 1;
            }
        }
        let alternating_key = RowPlaneWorkloadKey {
            density,
            workload: RowPlaneRuntimeWorkload::AlternatingFailure,
            phase_length: 1,
        };
        let alternating_loss_or_tie =
            alternating_is_loss_or_tie(alternating_key, &measurement_map)?;
        let passes = row_selected_nondominated
            && plane_selected_nondominated
            && strict_lengths.len() >= 2
            && eager_dual_losses < PRIMARY_PHASE_SHIFT_LENGTHS.len()
            && alternating_loss_or_tie;
        per_density.push(RowPlaneDensityDecision {
            density,
            row_lifecycle_selected_nondominated: row_selected_nondominated,
            plane_eligibility_selected_nondominated: plane_selected_nondominated,
            phase_shift_strict_lengths: strict_lengths,
            loses_to_eager_dual_in_every_phase_shift: eager_dual_losses
                == PRIMARY_PHASE_SHIFT_LENGTHS.len(),
            alternating_is_explicit_loss_or_tie: alternating_loss_or_tie,
            passes,
        });
    }
    let selected_bright_spot = per_density.iter().all(|decision| decision.passes);
    let hold_reason = if selected_bright_spot {
        None
    } else {
        per_density
            .iter()
            .find(|decision| !decision.passes)
            .map(|decision| {
                format!(
                    "{} did not satisfy the complete bright-spot rule",
                    decision.density.label()
                )
            })
    };
    Ok(RowPlaneBrightSpotDecision {
        matrix_complete,
        selected_bright_spot,
        hold_reason,
        per_density,
    })
}

fn selected_nondominated(
    key: RowPlaneWorkloadKey,
    measurement_map: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<bool, RowPlaneRuntimeError> {
    let selected = measurement_map
        .get(&(key, RowPlaneRuntimePolicy::Selected))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    for policy in [
        RowPlaneRuntimePolicy::FixedRow,
        RowPlaneRuntimePolicy::FixedPlane,
        RowPlaneRuntimePolicy::EagerDual,
    ] {
        let control = measurement_map
            .get(&(key, policy))
            .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
        if row_plane_measurement_dominates(control, selected)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn selected_dominates_fixed_layouts(
    key: RowPlaneWorkloadKey,
    measurement_map: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<bool, RowPlaneRuntimeError> {
    let selected = measurement_map
        .get(&(key, RowPlaneRuntimePolicy::Selected))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    let fixed_row = measurement_map
        .get(&(key, RowPlaneRuntimePolicy::FixedRow))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    let fixed_plane = measurement_map
        .get(&(key, RowPlaneRuntimePolicy::FixedPlane))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    Ok(row_plane_measurement_dominates(selected, fixed_row)?
        && row_plane_measurement_dominates(selected, fixed_plane)?)
}

fn alternating_is_loss_or_tie(
    key: RowPlaneWorkloadKey,
    measurement_map: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<bool, RowPlaneRuntimeError> {
    let selected = measurement_map
        .get(&(key, RowPlaneRuntimePolicy::Selected))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
    for policy in [
        RowPlaneRuntimePolicy::FixedRow,
        RowPlaneRuntimePolicy::FixedPlane,
        RowPlaneRuntimePolicy::EagerDual,
    ] {
        let other = measurement_map
            .get(&(key, policy))
            .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
        if !row_plane_measurement_dominates(selected, other)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn summarize_u64(values: &[u64]) -> Result<RuntimeDistributionSummaryU64, RowPlaneRuntimeError> {
    if values.is_empty() {
        return Err(RowPlaneRuntimeError::BenchmarkRejected);
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let median = percentile_u64(&sorted, 50)?;
    let mut deviations = sorted
        .iter()
        .map(|value| value.abs_diff(median))
        .collect::<Vec<_>>();
    deviations.sort_unstable();
    Ok(RuntimeDistributionSummaryU64 {
        sample_count: sorted.len(),
        median,
        p5: percentile_u64(&sorted, 5)?,
        p95: percentile_u64(&sorted, 95)?,
        minimum: *sorted
            .first()
            .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?,
        mad: percentile_u64(&deviations, 50)?,
    })
}

fn percentile_u64(sorted: &[u64], percentile: usize) -> Result<u64, RowPlaneRuntimeError> {
    let index = nearest_rank_index(sorted.len(), percentile)?;
    sorted
        .get(index)
        .copied()
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)
}

fn nearest_rank_index(length: usize, percentile: usize) -> Result<usize, RowPlaneRuntimeError> {
    if length == 0 || percentile == 0 || percentile > 100 {
        return Err(RowPlaneRuntimeError::BenchmarkRejected);
    }
    percentile
        .checked_mul(length)
        .and_then(|value| value.checked_add(99))
        .ok_or(RowPlaneRuntimeError::ArithmeticOverflow("percentile rank"))?
        .checked_div(100)
        .and_then(|rank| rank.checked_sub(1))
        .ok_or(RowPlaneRuntimeError::BenchmarkRejected)
}

fn normalize_ns_per_unit(total_ns: u64, units: usize) -> Result<u64, RowPlaneRuntimeError> {
    let units = u128::try_from(units)
        .map_err(|_| RowPlaneRuntimeError::ArithmeticOverflow("units to u128"))?;
    if units == 0 {
        return Err(RowPlaneRuntimeError::BenchmarkRejected);
    }
    duration_ns((u128::from(total_ns) + units / 2) / units)
}

fn next_calibration_iterations(
    total_ns: u64,
    target_sample_ns: u64,
    iterations: usize,
) -> Result<usize, RowPlaneRuntimeError> {
    let growth = if total_ns == 0 {
        2_u64
    } else {
        u64::max(2, target_sample_ns.div_ceil(total_ns))
    };
    iterations
        .checked_mul(
            usize::try_from(growth)
                .map_err(|_| RowPlaneRuntimeError::ArithmeticOverflow("growth to usize"))?,
        )
        .ok_or(RowPlaneRuntimeError::ArithmeticOverflow(
            "iterations per sample",
        ))
}

fn write_summary_u64(
    output: &mut String,
    label: &str,
    summary: &RuntimeDistributionSummaryU64,
) -> Result<(), RowPlaneRuntimeError> {
    writeln!(output, "{label}_median={}", summary.median)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "{label}_p5={}", summary.p5)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "{label}_p95={}", summary.p95)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "{label}_minimum={}", summary.minimum)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(output, "{label}_mad={}", summary.mad)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    Ok(())
}

fn join_phase_orientations(orientations: &[RowPlanePhaseOrientation]) -> String {
    orientations
        .iter()
        .map(|orientation| orientation.label())
        .collect::<Vec<_>>()
        .join(",")
}

fn benchmark_identity(
    mode: RowPlaneRuntimeMode,
    host: &RowPlaneHostEnvironment,
    measurements: &[RowPlanePolicyMeasurement],
    conversions: &[RowPlaneConversionMeasurement],
    inputs: BenchmarkIdentityInputs<'_>,
) -> Result<String, RowPlaneRuntimeError> {
    let mut fingerprint = String::new();
    writeln!(fingerprint, "schema={ROW_PLANE_RUNTIME_SCHEMA_VERSION}")
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "tool_version={}", inputs.tool_version)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "source_build_identity={}",
        inputs.source_build_identity
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "executable_sha256={}",
        inputs.executable_sha256
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "build_configuration={}",
        encode_value(inputs.build_configuration)
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "cargo_lock_sha256={}",
        inputs.cargo_lock_sha256
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "mode={}", mode.label())
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "release_profile={}", host.release_profile)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "target={}", host.target_triple)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "rustc={}", host.rustc_version)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "cpu={}", host.processor_identifier)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "power_policy={}", host.power_policy)
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(
        fingerprint,
        "thread_affinity_pinned={}",
        host.thread_affinity_pinned
    )
    .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if let Some(core) = host.pinned_logical_core {
        writeln!(fingerprint, "pinned_logical_core={core}")
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    writeln!(fingerprint, "sample_count={}", mode.sample_count())
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "target_sample_ns={}", mode.target_sample_ns())
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    writeln!(fingerprint, "random_seed={:#018x}", mode.random_seed())
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    for conversion in conversions {
        writeln!(
            fingerprint,
            "conversion={}|{}|{}|{}",
            conversion.direction.label(),
            conversion.sample_count,
            conversion.read_bytes,
            conversion.write_bytes
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    for measurement in measurements {
        writeln!(
            fingerprint,
            "measurement={}|{}|{}|{}|{}",
            measurement.workload.label(),
            measurement.policy.label(),
            measurement.sample_count,
            measurement.phase_count,
            measurement.operations_per_call
        )
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    }
    Ok(sha256_hex(fingerprint.as_bytes()))
}

#[derive(Clone, Copy)]
struct BenchmarkIdentityInputs<'a> {
    tool_version: &'a str,
    source_build_identity: &'a str,
    executable_sha256: &'a str,
    build_configuration: &'a str,
    cargo_lock_sha256: &'a str,
}

fn gather_host_environment() -> Result<RowPlaneHostEnvironment, RowPlaneRuntimeError> {
    if std::env::consts::ARCH != "x86_64"
        || std::env::consts::OS != "windows"
        || std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_else(|_| "msvc".to_owned()) != "msvc"
    {
        return Err(RowPlaneRuntimeError::UnsupportedHostTarget);
    }
    let available_parallelism = std::thread::available_parallelism()
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?
        .get();
    let logical_processor_count = core_affinity::get_core_ids()
        .map_or(available_parallelism, |ids| {
            ids.len().max(available_parallelism)
        });
    Ok(RowPlaneHostEnvironment {
        target_triple: "x86_64-pc-windows-msvc".to_owned(),
        target_arch: "x86_64".to_owned(),
        target_os: "windows".to_owned(),
        target_env: "msvc".to_owned(),
        rustc_version: command_output_text("rustc", &["-Vv"])
            .unwrap_or_else(|_| "unavailable".to_owned()),
        processor_identifier: std::env::var("PROCESSOR_IDENTIFIER")
            .unwrap_or_else(|_| "unknown".to_owned()),
        available_parallelism,
        logical_processor_count,
        power_policy: command_output_text("powercfg", &["/GETACTIVESCHEME"])
            .unwrap_or_else(|_| "unavailable".to_owned()),
        release_profile: !cfg!(debug_assertions),
        thread_affinity_pinned: false,
        pinned_logical_core: None,
    })
}

fn pin_benchmark_thread(host: &mut RowPlaneHostEnvironment) {
    if let Some(core) = core_affinity::get_core_ids().and_then(|ids| ids.into_iter().next()) {
        if core_affinity::set_for_current(core) {
            host.thread_affinity_pinned = true;
            host.pinned_logical_core = Some(core.id);
        }
    }
}

fn cargo_lock_sha256(repo_root: &Path) -> Result<String, RowPlaneRuntimeError> {
    let bytes = fs::read(repo_root.join("Cargo.lock"))
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    Ok(sha256_hex(&bytes))
}

fn current_executable_sha256() -> Result<String, RowPlaneRuntimeError> {
    let path = std::env::current_exe().map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    let bytes = fs::read(path).map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    Ok(sha256_hex(&bytes))
}

fn normalized_build_configuration() -> String {
    let mut lines = Vec::new();
    push_build_configuration_entry(
        &mut lines,
        "compile_profile",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        },
    );
    push_build_configuration_entry(
        &mut lines,
        "cfg_debug_assertions",
        if cfg!(debug_assertions) {
            "true"
        } else {
            "false"
        },
    );
    push_build_configuration_env(&mut lines, "PROFILE", option_env!("PROFILE"));
    push_build_configuration_env(&mut lines, "DEBUG", option_env!("DEBUG"));
    push_build_configuration_env(&mut lines, "OPT_LEVEL", option_env!("OPT_LEVEL"));
    push_build_configuration_env(&mut lines, "RUSTFLAGS", option_env!("RUSTFLAGS"));
    push_build_configuration_env(
        &mut lines,
        "CARGO_ENCODED_RUSTFLAGS",
        option_env!("CARGO_ENCODED_RUSTFLAGS"),
    );
    push_build_configuration_env(&mut lines, "TARGET", option_env!("TARGET"));
    lines.join("\n")
}

fn push_build_configuration_entry(lines: &mut Vec<String>, key: &str, value: &str) {
    lines.push(format!("{key}={value}"));
}

fn push_build_configuration_env(lines: &mut Vec<String>, key: &str, value: Option<&'static str>) {
    push_build_configuration_entry(lines, key, value.unwrap_or(""));
}

fn source_build_identity(repo_root: &Path) -> Result<String, RowPlaneRuntimeError> {
    let mut files = vec![repo_root.join("Cargo.toml")];
    collect_source_identity_files(&repo_root.join("src"), &mut files)?;
    files.sort();
    let mut hasher = Sha256::new();
    for file in files {
        let relative = file
            .strip_prefix(repo_root)
            .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        hasher.update(relative.to_string_lossy().replace('/', "\\").as_bytes());
        hasher.update([0_u8]);
        hasher.update(fs::read(file).map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?);
        hasher.update([0_u8]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

fn collect_source_identity_files(
    directory: &Path,
    files: &mut Vec<PathBuf>,
) -> Result<(), RowPlaneRuntimeError> {
    for entry in fs::read_dir(directory).map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)? {
        let entry = entry.map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
        let path = entry.path();
        if path.is_dir() {
            collect_source_identity_files(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(())
}

fn shuffle_work_items(items: &mut [(usize, RowPlaneRuntimePolicy)], mut state: u64) {
    for index in (1..items.len()).rev() {
        state = next_random(state);
        let swap = usize::try_from(state % u64::try_from(index + 1).unwrap_or(1)).unwrap_or(0);
        items.swap(index, swap);
    }
}

fn next_random(mut state: u64) -> u64 {
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    state.wrapping_mul(0x2545_f491_4f6c_dd1d)
}

fn encode_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace(']', "\\]")
}

fn sha256_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn command_output_text(program: &str, args: &[&str]) -> Result<String, RowPlaneRuntimeError> {
    let output = Command::new(program)
        .args(args)
        .output()
        .map_err(|_| RowPlaneRuntimeError::BenchmarkRejected)?;
    if !output.status.success() {
        return Err(RowPlaneRuntimeError::BenchmarkRejected);
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn duration_ns(nanos: u128) -> Result<u64, RowPlaneRuntimeError> {
    u64::try_from(nanos).map_err(|_| RowPlaneRuntimeError::ArithmeticOverflow("timing to u64"))
}

#[derive(Clone)]
struct ReportReproductionSummary {
    tool_version: String,
    source_build_identity: String,
    executable_sha256: String,
    build_configuration: String,
    cargo_lock_sha256: String,
    mode: RowPlaneRuntimeMode,
    benchmark_identity: String,
    randomized_order_seed: u64,
    benchmark_threads: usize,
    warmup_passes: usize,
    required_sample_ns: u64,
    host: RowPlaneHostEnvironment,
    conversions: BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
    measurements: BTreeMap<(RowPlaneWorkloadKey, RowPlaneRuntimePolicy), RowPlanePolicyMeasurement>,
    decision: RowPlaneBrightSpotDecision,
    dominance: BTreeMap<String, bool>,
}

fn build_report_reproduction_summary(
    report: &RowPlaneRuntimeReport,
) -> Result<ReportReproductionSummary, RowPlaneRuntimeError> {
    let conversions = report
        .conversions
        .iter()
        .map(|conversion| (conversion.direction, conversion.clone()))
        .collect::<BTreeMap<_, _>>();
    let measurements = report
        .measurements
        .iter()
        .map(|measurement| {
            (
                (measurement.workload, measurement.policy),
                measurement.clone(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    validate_conversion_map(report.mode, report.required_sample_ns, &conversions)?;
    validate_measurement_map(report.mode, report.required_sample_ns, &measurements)?;
    let recomputed_oracles =
        compute_oracle_evaluations(report.mode, &report.measurements, &report.conversions)?
            .into_iter()
            .map(|oracle| (oracle.workload, oracle))
            .collect::<BTreeMap<_, _>>();
    let serialized_oracles = report
        .oracle_evaluations
        .iter()
        .map(|oracle| (oracle.workload, oracle.clone()))
        .collect::<BTreeMap<_, _>>();
    if recomputed_oracles != serialized_oracles {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "serialized oracle sections did not match recomputed oracle evaluation".to_owned(),
        ));
    }
    let recomputed_decision = compute_bright_spot_decision(report.mode, &report.measurements)?;
    if recomputed_decision != report.decision {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "serialized decision summary did not match recomputed dominance".to_owned(),
        ));
    }
    let dominance = build_dominance_map(&measurements)?;
    Ok(ReportReproductionSummary {
        tool_version: report.tool_version.to_owned(),
        source_build_identity: report.source_build_identity.clone(),
        executable_sha256: report.executable_sha256.clone(),
        build_configuration: report.build_configuration.clone(),
        cargo_lock_sha256: report.cargo_lock_sha256.clone(),
        mode: report.mode,
        benchmark_identity: report.benchmark_identity.clone(),
        randomized_order_seed: report.randomized_order_seed,
        benchmark_threads: report.benchmark_threads,
        warmup_passes: report.warmup_passes,
        required_sample_ns: report.required_sample_ns,
        host: report.host.clone(),
        conversions,
        measurements,
        decision: recomputed_decision,
        dominance,
    })
}

fn parse_report_reproduction_summary(
    text: &str,
) -> Result<ReportReproductionSummary, RowPlaneRuntimeError> {
    #[derive(Clone)]
    enum ActiveSection {
        Root,
        Conversion(String),
        Measurement(String),
        Oracle(String),
        Decision(String),
    }

    let mut root = BTreeMap::<String, String>::new();
    let mut conversion_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut measurement_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut oracle_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut decision_sections = BTreeMap::<String, BTreeMap<String, String>>::new();
    let mut active = ActiveSection::Root;

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') {
            let header = line
                .strip_prefix('[')
                .and_then(|value| value.strip_suffix(']'))
                .ok_or(RowPlaneRuntimeError::MalformedSerializedReport)?;
            let (kind, label) = header
                .split_once('=')
                .ok_or(RowPlaneRuntimeError::MalformedSerializedReport)?;
            let decoded = decode_value(label)?;
            active = match kind {
                "conversion" => ActiveSection::Conversion(decoded),
                "measurement" => ActiveSection::Measurement(decoded),
                "oracle" => ActiveSection::Oracle(decoded),
                "decision" => ActiveSection::Decision(decoded),
                _ => {
                    return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                        field: "section",
                        value: header.to_owned(),
                    })
                }
            };
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or(RowPlaneRuntimeError::MalformedSerializedReport)?;
        let decoded = decode_value(value)?;
        match &active {
            ActiveSection::Root => {
                root.insert(key.to_owned(), decoded);
            }
            ActiveSection::Conversion(label) => {
                conversion_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Measurement(label) => {
                measurement_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Oracle(label) => {
                oracle_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
            ActiveSection::Decision(label) => {
                decision_sections
                    .entry(label.clone())
                    .or_default()
                    .insert(key.to_owned(), decoded);
            }
        }
    }

    let schema = required_field(&root, "schema")?;
    if schema != ROW_PLANE_RUNTIME_SCHEMA_VERSION {
        return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
            field: "schema",
            value: schema.clone(),
        });
    }
    let tool_version = required_field(&root, "tool_version")?.clone();
    let source_build_identity = parse_report_sha256(&root, "source_build_identity")?;
    let executable_sha256 = parse_report_sha256(&root, "executable_sha256")?;
    let build_configuration = required_field(&root, "build_configuration")?.clone();
    let cargo_lock_sha256 = parse_report_sha256(&root, "cargo_lock_sha256")?;
    let mode = RowPlaneRuntimeMode::from_label(required_field(&root, "mode")?)?;
    let benchmark_identity = parse_report_sha256(&root, "benchmark_identity")?;
    let randomized_order_seed = parse_report_u64_hex(&root, "randomized_order_seed")?;
    let benchmark_threads = parse_report_usize(&root, "benchmark_threads")?;
    let warmup_passes = parse_report_usize(&root, "warmup_passes")?;
    let required_sample_ns = parse_report_u64(&root, "required_sample_ns")?;
    let host = RowPlaneHostEnvironment {
        target_triple: required_field(&root, "target_triple")?.clone(),
        target_arch: required_field(&root, "target_arch")?.clone(),
        target_os: required_field(&root, "target_os")?.clone(),
        target_env: required_field(&root, "target_env")?.clone(),
        rustc_version: required_field(&root, "rustc_version")?.clone(),
        processor_identifier: required_field(&root, "processor_identifier")?.clone(),
        available_parallelism: parse_report_usize(&root, "available_parallelism")?,
        logical_processor_count: parse_report_usize(&root, "logical_processor_count")?,
        power_policy: required_field(&root, "power_policy")?.clone(),
        release_profile: parse_report_bool(&root, "release_profile")?,
        thread_affinity_pinned: parse_report_bool(&root, "thread_affinity_pinned")?,
        pinned_logical_core: optional_report_usize(&root, "pinned_logical_core")?,
    };

    let expected_keys = row_plane_workload_matrix(mode);
    let mut conversions = BTreeMap::new();
    for direction in RowPlaneConversionDirection::ALL {
        let label = direction.label().to_owned();
        let section = conversion_sections.get(&label).ok_or(
            RowPlaneRuntimeError::MissingSerializedReportField("conversion"),
        )?;
        let measurement = build_conversion_measurement(direction, section)?;
        conversions.insert(direction, measurement);
    }
    validate_conversion_map(mode, required_sample_ns, &conversions)?;

    let expected_measurement_count = expected_keys.len() * RowPlaneRuntimePolicy::MEASURED.len();
    if measurement_sections.len() != expected_measurement_count {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "serialized report measurement count {} did not match expected {}",
            measurement_sections.len(),
            expected_measurement_count
        )));
    }
    let mut measurements = BTreeMap::new();
    for (label, section) in &measurement_sections {
        let (workload_label, policy_label) = label
            .split_once('|')
            .ok_or(RowPlaneRuntimeError::MalformedSerializedReport)?;
        let workload = RowPlaneWorkloadKey::from_label(workload_label)?;
        let policy = RowPlaneRuntimePolicy::from_label(policy_label)?;
        let measurement = build_policy_measurement(workload, policy, section)?;
        measurements.insert((workload, policy), measurement);
    }
    validate_measurement_map(mode, required_sample_ns, &measurements)?;

    let measurement_vec = measurements.values().cloned().collect::<Vec<_>>();
    let conversion_vec = conversions.values().cloned().collect::<Vec<_>>();
    let recomputed_oracles = compute_oracle_evaluations(mode, &measurement_vec, &conversion_vec)?
        .into_iter()
        .map(|oracle| (oracle.workload, oracle))
        .collect::<BTreeMap<_, _>>();
    let mut parsed_oracles = BTreeMap::new();
    for key in &expected_keys {
        let label = key.label();
        let section = oracle_sections
            .get(&label)
            .ok_or(RowPlaneRuntimeError::MissingSerializedReportField("oracle"))?;
        let oracle = build_oracle_evaluation(*key, section)?;
        parsed_oracles.insert(*key, oracle);
    }
    if parsed_oracles != recomputed_oracles {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "serialized oracle sections did not match recomputed oracle evaluation".to_owned(),
        ));
    }

    let parsed_decision = build_decision_summary(&decision_sections)?;
    let recomputed_decision = compute_bright_spot_decision(mode, &measurement_vec)?;
    if parsed_decision != recomputed_decision {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "serialized decision summary did not match recomputed dominance".to_owned(),
        ));
    }

    let dominance = build_dominance_map(&measurements)?;
    Ok(ReportReproductionSummary {
        tool_version,
        source_build_identity,
        executable_sha256,
        build_configuration,
        cargo_lock_sha256,
        mode,
        benchmark_identity,
        randomized_order_seed,
        benchmark_threads,
        warmup_passes,
        required_sample_ns,
        host,
        conversions,
        measurements,
        decision: recomputed_decision,
        dominance,
    })
}

fn compare_report_reproduction_summary(
    current: &ReportReproductionSummary,
    reference: &ReportReproductionSummary,
) -> Option<String> {
    if !current.mode.allows_admission() {
        return Some(
            "second-process reproduction applies only to accepted-release reports".to_owned(),
        );
    }
    if reference.mode != current.mode {
        return Some(format!(
            "reference mode {} did not match current mode {}",
            reference.mode.label(),
            current.mode.label()
        ));
    }
    if reference.tool_version != current.tool_version {
        return Some(format!(
            "tool version mismatch: current={} reference={}",
            current.tool_version, reference.tool_version
        ));
    }
    if reference.source_build_identity != current.source_build_identity {
        return Some(format!(
            "source build identity mismatch: current={} reference={}",
            current.source_build_identity, reference.source_build_identity
        ));
    }
    if reference.executable_sha256 != current.executable_sha256 {
        return Some(format!(
            "executable SHA-256 mismatch: current={} reference={}",
            current.executable_sha256, reference.executable_sha256
        ));
    }
    if reference.build_configuration != current.build_configuration {
        return Some(
            "build configuration mismatch between current and reference reports".to_owned(),
        );
    }
    if reference.cargo_lock_sha256 != current.cargo_lock_sha256 {
        return Some(format!(
            "Cargo.lock SHA-256 mismatch: current={} reference={}",
            current.cargo_lock_sha256, reference.cargo_lock_sha256
        ));
    }
    if reference.randomized_order_seed != current.randomized_order_seed
        || reference.benchmark_threads != current.benchmark_threads
        || reference.warmup_passes != current.warmup_passes
        || reference.required_sample_ns != current.required_sample_ns
    {
        return Some("benchmark parameter mismatch between reports".to_owned());
    }
    if reference.host != current.host {
        return Some("host identity mismatch between current and reference reports".to_owned());
    }
    if let Some(reason) =
        compare_conversion_identity_maps(&current.conversions, &reference.conversions)
    {
        return Some(reason);
    }
    if let Some(reason) =
        compare_measurement_identity_maps(&current.measurements, &reference.measurements)
    {
        return Some(reason);
    }
    if reference.dominance != current.dominance {
        return Some("dominance directions did not reproduce".to_owned());
    }
    if reference.decision != current.decision {
        return Some("bright-spot decision summary did not reproduce".to_owned());
    }
    if reference.benchmark_identity != current.benchmark_identity {
        return Some(format!(
            "benchmark identity mismatch: current={} reference={}",
            current.benchmark_identity, reference.benchmark_identity
        ));
    }
    None
}

fn compare_conversion_identity_maps(
    current: &BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
    reference: &BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
) -> Option<String> {
    if current.keys().collect::<Vec<_>>() != reference.keys().collect::<Vec<_>>() {
        return Some("conversion measurement keys did not match".to_owned());
    }
    for (direction, current_measurement) in current {
        let Some(reference_measurement) = reference.get(direction) else {
            return Some("reference report is missing a conversion measurement".to_owned());
        };
        if current_measurement.sample_count != reference_measurement.sample_count
            || current_measurement.read_bytes != reference_measurement.read_bytes
            || current_measurement.write_bytes != reference_measurement.write_bytes
            || current_measurement.peak_live_bytes != reference_measurement.peak_live_bytes
            || current_measurement.input_digest != reference_measurement.input_digest
            || current_measurement.output_digest != reference_measurement.output_digest
        {
            return Some(format!(
                "conversion identity mismatch for {}",
                direction.label()
            ));
        }
    }
    None
}

fn compare_measurement_identity_maps(
    current: &BTreeMap<(RowPlaneWorkloadKey, RowPlaneRuntimePolicy), RowPlanePolicyMeasurement>,
    reference: &BTreeMap<(RowPlaneWorkloadKey, RowPlaneRuntimePolicy), RowPlanePolicyMeasurement>,
) -> Option<String> {
    if current.keys().collect::<Vec<_>>() != reference.keys().collect::<Vec<_>>() {
        return Some("measurement keys did not match".to_owned());
    }
    for (key, current_measurement) in current {
        let Some(reference_measurement) = reference.get(key) else {
            return Some("reference report is missing a workload measurement".to_owned());
        };
        if current_measurement.sample_count != reference_measurement.sample_count
            || current_measurement.phase_count != reference_measurement.phase_count
            || current_measurement.operations_per_call != reference_measurement.operations_per_call
            || current_measurement.phase_orientations != reference_measurement.phase_orientations
            || current_measurement.exact_cost != reference_measurement.exact_cost
            || current_measurement.warmup_output_digest
                != reference_measurement.warmup_output_digest
            || current_measurement.retained_output_digest
                != reference_measurement.retained_output_digest
        {
            return Some(format!(
                "measurement identity mismatch for {} {}",
                key.0.label(),
                key.1.label()
            ));
        }
    }
    None
}

fn build_dominance_map(
    measurements: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<BTreeMap<String, bool>, RowPlaneRuntimeError> {
    let mut map = BTreeMap::new();
    let mode = if measurements.len()
        == row_plane_workload_matrix(RowPlaneRuntimeMode::AcceptedRelease).len()
            * RowPlaneRuntimePolicy::MEASURED.len()
    {
        RowPlaneRuntimeMode::AcceptedRelease
    } else {
        RowPlaneRuntimeMode::QuickDiagnostic
    };
    for key in row_plane_workload_matrix(mode) {
        for candidate in RowPlaneRuntimePolicy::MEASURED {
            for control in RowPlaneRuntimePolicy::MEASURED {
                if candidate == control {
                    continue;
                }
                let candidate_measurement = measurements
                    .get(&(key, candidate))
                    .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
                let control_measurement = measurements
                    .get(&(key, control))
                    .ok_or(RowPlaneRuntimeError::BenchmarkRejected)?;
                map.insert(
                    format!("{}|{}|{}", key.label(), candidate.label(), control.label()),
                    row_plane_measurement_dominates(candidate_measurement, control_measurement)?,
                );
            }
        }
    }
    Ok(map)
}

fn validate_conversion_map(
    mode: RowPlaneRuntimeMode,
    required_sample_ns: u64,
    conversions: &BTreeMap<RowPlaneConversionDirection, RowPlaneConversionMeasurement>,
) -> Result<(), RowPlaneRuntimeError> {
    if conversions.len() != RowPlaneConversionDirection::ALL.len() {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "serialized report did not contain both conversion directions".to_owned(),
        ));
    }
    for conversion in conversions.values() {
        validate_conversion_measurement(mode, required_sample_ns, conversion)?;
    }
    Ok(())
}

fn validate_measurement_map(
    mode: RowPlaneRuntimeMode,
    required_sample_ns: u64,
    measurements: &BTreeMap<
        (RowPlaneWorkloadKey, RowPlaneRuntimePolicy),
        RowPlanePolicyMeasurement,
    >,
) -> Result<(), RowPlaneRuntimeError> {
    let expected_count =
        row_plane_workload_matrix(mode).len() * RowPlaneRuntimePolicy::MEASURED.len();
    if measurements.len() != expected_count {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "measurement count {} did not match expected {}",
            measurements.len(),
            expected_count
        )));
    }
    for measurement in measurements.values() {
        validate_policy_measurement(mode, required_sample_ns, measurement)?;
    }
    Ok(())
}

fn validate_conversion_measurement(
    mode: RowPlaneRuntimeMode,
    required_sample_ns: u64,
    measurement: &RowPlaneConversionMeasurement,
) -> Result<(), RowPlaneRuntimeError> {
    if measurement.sample_count != mode.sample_count() || measurement.iterations_per_sample == 0 {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "conversion {} has invalid sample or iteration count",
            measurement.direction.label()
        )));
    }
    validate_summary_sample_count(&measurement.latency_ns_per_call, measurement.sample_count)?;
    validate_positive_summary(&measurement.latency_ns_per_call)?;
    validate_summary_reaches_target(
        &measurement.latency_ns_per_call,
        measurement.iterations_per_sample,
        required_sample_ns,
    )?;
    validate_sha256_text(&measurement.input_digest, "conversion input digest")?;
    validate_sha256_text(&measurement.output_digest, "conversion output digest")?;
    if measurement.read_bytes != ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES
        || measurement.write_bytes != ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES
        || measurement.peak_live_bytes != ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES
    {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "conversion {} byte accounting did not match the frozen representation",
            measurement.direction.label()
        )));
    }
    Ok(())
}

fn validate_policy_measurement(
    mode: RowPlaneRuntimeMode,
    required_sample_ns: u64,
    measurement: &RowPlanePolicyMeasurement,
) -> Result<(), RowPlaneRuntimeError> {
    if measurement.sample_count != mode.sample_count() || measurement.iterations_per_sample == 0 {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "measurement {} {} has invalid sample or iteration count",
            measurement.workload.label(),
            measurement.policy.label()
        )));
    }
    for summary in [
        &measurement.preparation_ns_per_call,
        &measurement.conversion_ns_per_call,
        &measurement.total_latency_ns_per_call,
        &measurement.total_latency_ns_per_operation,
    ] {
        validate_summary_sample_count(summary, measurement.sample_count)?;
    }
    validate_zero_or_positive_summary(&measurement.preparation_ns_per_call)?;
    validate_zero_or_positive_summary(&measurement.conversion_ns_per_call)?;
    validate_positive_summary(&measurement.total_latency_ns_per_call)?;
    validate_positive_summary(&measurement.total_latency_ns_per_operation)?;
    validate_summary_reaches_target(
        &measurement.total_latency_ns_per_call,
        measurement.iterations_per_sample,
        required_sample_ns,
    )?;
    validate_sha256_text(&measurement.warmup_output_digest, "warmup digest")?;
    validate_sha256_text(&measurement.retained_output_digest, "retained digest")?;
    if measurement.phase_count != measurement.exact_cost.phase_count
        || measurement.operations_per_call != measurement.exact_cost.operations_per_call
        || measurement.exact_cost.operations_per_call == 0
    {
        return Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "measurement {} {} exact structural counts disagreed with the header",
            measurement.workload.label(),
            measurement.policy.label()
        )));
    }
    Ok(())
}

fn validate_summary_sample_count(
    summary: &RuntimeDistributionSummaryU64,
    expected_sample_count: usize,
) -> Result<(), RowPlaneRuntimeError> {
    if summary.sample_count != expected_sample_count {
        Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "summary sample count did not match the measurement sample count".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_positive_summary(
    summary: &RuntimeDistributionSummaryU64,
) -> Result<(), RowPlaneRuntimeError> {
    if [summary.median, summary.p5, summary.p95, summary.minimum]
        .into_iter()
        .any(|value| value == 0)
    {
        Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "latency summaries must contain strictly positive values".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_zero_or_positive_summary(
    summary: &RuntimeDistributionSummaryU64,
) -> Result<(), RowPlaneRuntimeError> {
    if summary.p5 > summary.p95 || summary.minimum > summary.p95 {
        Err(RowPlaneRuntimeError::BenchmarkRejectedReason(
            "summary percentiles were malformed".to_owned(),
        ))
    } else {
        Ok(())
    }
}

fn validate_summary_reaches_target(
    summary: &RuntimeDistributionSummaryU64,
    iterations_per_sample: usize,
    required_sample_ns: u64,
) -> Result<(), RowPlaneRuntimeError> {
    let reconstructed = u128::from(summary.median)
        .checked_mul(
            u128::try_from(iterations_per_sample)
                .map_err(|_| RowPlaneRuntimeError::ArithmeticOverflow("iterations to u128"))?,
        )
        .ok_or(RowPlaneRuntimeError::ArithmeticOverflow("sample elapsed"))?;
    if reconstructed < u128::from(required_sample_ns) {
        Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "calibrated median sample timing {reconstructed} ns stayed below the required sample target {required_sample_ns} ns"
        )))
    } else {
        Ok(())
    }
}

fn build_conversion_measurement(
    direction: RowPlaneConversionDirection,
    section: &BTreeMap<String, String>,
) -> Result<RowPlaneConversionMeasurement, RowPlaneRuntimeError> {
    Ok(RowPlaneConversionMeasurement {
        direction,
        sample_count: parse_report_usize(section, "sample_count")?,
        iterations_per_sample: parse_report_usize(section, "iterations_per_sample")?,
        input_digest: parse_report_sha256(section, "input_digest")?,
        output_digest: parse_report_sha256(section, "output_digest")?,
        read_bytes: parse_report_usize(section, "read_bytes")?,
        write_bytes: parse_report_usize(section, "write_bytes")?,
        peak_live_bytes: parse_report_usize(section, "peak_live_bytes")?,
        latency_ns_per_call: parse_summary_u64(section, "latency_ns_per_call")?,
    })
}

fn build_policy_measurement(
    workload: RowPlaneWorkloadKey,
    policy: RowPlaneRuntimePolicy,
    section: &BTreeMap<String, String>,
) -> Result<RowPlanePolicyMeasurement, RowPlaneRuntimeError> {
    let sample_count = parse_report_usize(section, "sample_count")?;
    Ok(RowPlanePolicyMeasurement {
        workload,
        policy,
        sample_count,
        iterations_per_sample: parse_report_usize(section, "iterations_per_sample")?,
        phase_count: parse_report_usize(section, "phase_count")?,
        operations_per_call: parse_report_usize(section, "operations_per_call")?,
        phase_orientations: parse_phase_orientations(required_field(
            section,
            "phase_orientations",
        )?)?,
        preparation_ns_per_call: parse_summary_u64(section, "preparation_ns_per_call")?,
        conversion_ns_per_call: parse_summary_u64(section, "conversion_ns_per_call")?,
        total_latency_ns_per_call: parse_summary_u64(section, "total_latency_ns_per_call")?,
        total_latency_ns_per_operation: parse_summary_u64(
            section,
            "total_latency_ns_per_operation",
        )?,
        exact_cost: parse_exact_cost(section)?,
        warmup_output_digest: parse_report_sha256(section, "warmup_output_digest")?,
        retained_output_digest: parse_report_sha256(section, "retained_output_digest")?,
    })
}

fn build_oracle_evaluation(
    workload: RowPlaneWorkloadKey,
    section: &BTreeMap<String, String>,
) -> Result<RowPlaneOracleEvaluation, RowPlaneRuntimeError> {
    Ok(RowPlaneOracleEvaluation {
        workload,
        phase_orientations: parse_phase_orientations(required_field(
            section,
            "phase_orientations",
        )?)?,
        total_latency_ns_per_call_median: parse_report_u64(
            section,
            "total_latency_ns_per_call_median",
        )?,
        total_latency_ns_per_operation_median: parse_report_u64(
            section,
            "total_latency_ns_per_operation_median",
        )?,
        output_digest: parse_report_sha256(section, "output_digest")?,
        exact_cost: parse_exact_cost(section)?,
    })
}

fn build_decision_summary(
    sections: &BTreeMap<String, BTreeMap<String, String>>,
) -> Result<RowPlaneBrightSpotDecision, RowPlaneRuntimeError> {
    let global =
        sections
            .get("global")
            .ok_or(RowPlaneRuntimeError::MissingSerializedReportField(
                "decision-global",
            ))?;
    let mut per_density = Vec::new();
    for density in RowPlaneRuntimeDensity::ALL {
        if let Some(section) = sections.get(density.label()) {
            let lengths = required_field(section, "phase_shift_strict_lengths")?;
            let phase_shift_strict_lengths = if lengths.is_empty() {
                Vec::new()
            } else {
                lengths
                    .split(',')
                    .map(|value| {
                        value.parse::<usize>().map_err(|_| {
                            RowPlaneRuntimeError::InvalidSerializedReportField {
                                field: "phase_shift_strict_lengths",
                                value: lengths.clone(),
                            }
                        })
                    })
                    .collect::<Result<Vec<_>, _>>()?
            };
            per_density.push(RowPlaneDensityDecision {
                density,
                row_lifecycle_selected_nondominated: parse_report_bool(
                    section,
                    "row_lifecycle_selected_nondominated",
                )?,
                plane_eligibility_selected_nondominated: parse_report_bool(
                    section,
                    "plane_eligibility_selected_nondominated",
                )?,
                phase_shift_strict_lengths,
                loses_to_eager_dual_in_every_phase_shift: parse_report_bool(
                    section,
                    "loses_to_eager_dual_in_every_phase_shift",
                )?,
                alternating_is_explicit_loss_or_tie: parse_report_bool(
                    section,
                    "alternating_is_explicit_loss_or_tie",
                )?,
                passes: parse_report_bool(section, "passes")?,
            });
        }
    }
    Ok(RowPlaneBrightSpotDecision {
        matrix_complete: parse_report_bool(global, "matrix_complete")?,
        selected_bright_spot: parse_report_bool(global, "selected_bright_spot")?,
        hold_reason: optional_decoded_field(global, "hold_reason"),
        per_density,
    })
}

fn parse_exact_cost(
    section: &BTreeMap<String, String>,
) -> Result<RowPlaneExecutionCost, RowPlaneRuntimeError> {
    Ok(RowPlaneExecutionCost {
        phase_count: parse_report_usize(section, "exact_phase_count")?,
        operations_per_call: parse_report_usize(section, "exact_operations_per_call")?,
        row_operations: parse_report_u64(section, "exact_row_operations")?,
        plane_operations: parse_report_u64(section, "exact_plane_operations")?,
        conversion_count: parse_report_u64(section, "exact_conversion_count")?,
        conversion_read_bytes: parse_report_usize(section, "exact_conversion_read_bytes")?,
        conversion_write_bytes: parse_report_usize(section, "exact_conversion_write_bytes")?,
        conversion_bytes: parse_report_usize(section, "exact_conversion_bytes")?,
        derived_plane_masks: parse_report_u64(section, "exact_derived_plane_masks")?,
        derived_row_reconstructions: parse_report_u64(
            section,
            "exact_derived_row_reconstructions",
        )?,
        coherent_counterpart_writes: parse_report_u64(
            section,
            "exact_coherent_counterpart_writes",
        )?,
        resident_bytes: parse_report_usize(section, "exact_resident_bytes")?,
        peak_live_bytes: parse_report_usize(section, "exact_peak_live_bytes")?,
    })
}

fn parse_summary_u64(
    section: &BTreeMap<String, String>,
    prefix: &str,
) -> Result<RuntimeDistributionSummaryU64, RowPlaneRuntimeError> {
    let sample_count_field = format!("{prefix}_sample_count");
    let median_field = format!("{prefix}_median");
    let p5_field = format!("{prefix}_p5");
    let p95_field = format!("{prefix}_p95");
    let minimum_field = format!("{prefix}_minimum");
    let mad_field = format!("{prefix}_mad");
    Ok(RuntimeDistributionSummaryU64 {
        sample_count: parse_dynamic_usize(section, &sample_count_field)
            .or_else(|_| parse_report_usize(section, "sample_count"))?,
        median: parse_dynamic_u64(section, &median_field)?,
        p5: parse_dynamic_u64(section, &p5_field)?,
        p95: parse_dynamic_u64(section, &p95_field)?,
        minimum: parse_dynamic_u64(section, &minimum_field)?,
        mad: parse_dynamic_u64(section, &mad_field)?,
    })
}

fn parse_phase_orientations(
    text: &str,
) -> Result<Vec<RowPlanePhaseOrientation>, RowPlaneRuntimeError> {
    if text.is_empty() {
        return Ok(Vec::new());
    }
    text.split(',')
        .map(RowPlanePhaseOrientation::from_label)
        .collect()
}

fn required_field<'a>(
    section: &'a BTreeMap<String, String>,
    field: &'static str,
) -> Result<&'a String, RowPlaneRuntimeError> {
    section
        .get(field)
        .ok_or(RowPlaneRuntimeError::MissingSerializedReportField(field))
}

fn optional_decoded_field(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Option<String> {
    section.get(field).cloned()
}

fn parse_report_bool(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<bool, RowPlaneRuntimeError> {
    match required_field(section, field)?.as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        value => Err(RowPlaneRuntimeError::InvalidSerializedReportField {
            field,
            value: value.to_owned(),
        }),
    }
}

fn parse_report_usize(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<usize, RowPlaneRuntimeError> {
    required_field(section, field)?
        .parse::<usize>()
        .map_err(|_| RowPlaneRuntimeError::InvalidSerializedReportField {
            field,
            value: section.get(field).cloned().unwrap_or_default(),
        })
}

fn optional_report_usize(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<Option<usize>, RowPlaneRuntimeError> {
    if let Some(value) = section.get(field) {
        value.parse::<usize>().map(Some).map_err(|_| {
            RowPlaneRuntimeError::InvalidSerializedReportField {
                field,
                value: value.clone(),
            }
        })
    } else {
        Ok(None)
    }
}

fn parse_report_u64(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<u64, RowPlaneRuntimeError> {
    required_field(section, field)?.parse::<u64>().map_err(|_| {
        RowPlaneRuntimeError::InvalidSerializedReportField {
            field,
            value: section.get(field).cloned().unwrap_or_default(),
        }
    })
}

fn parse_report_u64_hex(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<u64, RowPlaneRuntimeError> {
    let value = required_field(section, field)?;
    u64::from_str_radix(value.trim_start_matches("0x"), 16).map_err(|_| {
        RowPlaneRuntimeError::InvalidSerializedReportField {
            field,
            value: value.clone(),
        }
    })
}

fn parse_report_sha256(
    section: &BTreeMap<String, String>,
    field: &'static str,
) -> Result<String, RowPlaneRuntimeError> {
    let value = required_field(section, field)?.clone();
    validate_sha256_text(&value, field)?;
    Ok(value)
}

fn validate_sha256_text(text: &str, field: &str) -> Result<(), RowPlaneRuntimeError> {
    if text.len() != 64 || text.chars().any(|character| !character.is_ascii_hexdigit()) {
        Err(RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "{field} must be a 64-character hexadecimal digest"
        )))
    } else {
        Ok(())
    }
}

fn decode_value(value: &str) -> Result<String, RowPlaneRuntimeError> {
    let mut decoded = String::new();
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            match character {
                '\\' => decoded.push('\\'),
                'n' => decoded.push('\n'),
                'r' => decoded.push('\r'),
                ']' => decoded.push(']'),
                _ => {
                    return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
                        field: "encoded_value",
                        value: value.to_owned(),
                    })
                }
            }
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            decoded.push(character);
        }
    }
    if escaped {
        return Err(RowPlaneRuntimeError::InvalidSerializedReportField {
            field: "encoded_value",
            value: value.to_owned(),
        });
    }
    Ok(decoded)
}

fn parse_dynamic_usize(
    section: &BTreeMap<String, String>,
    field: &str,
) -> Result<usize, RowPlaneRuntimeError> {
    let value = section.get(field).ok_or_else(|| {
        RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "serialized report is missing required field {field}"
        ))
    })?;
    value.parse::<usize>().map_err(|_| {
        RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "serialized report field {field} is invalid"
        ))
    })
}

fn parse_dynamic_u64(
    section: &BTreeMap<String, String>,
    field: &str,
) -> Result<u64, RowPlaneRuntimeError> {
    let value = section.get(field).ok_or_else(|| {
        RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "serialized report is missing required field {field}"
        ))
    })?;
    value.parse::<u64>().map_err(|_| {
        RowPlaneRuntimeError::BenchmarkRejectedReason(format!(
            "serialized report field {field} is invalid"
        ))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_summary(median: u64, mad: u64) -> RuntimeDistributionSummaryU64 {
        RuntimeDistributionSummaryU64 {
            sample_count: ACCEPTED_SAMPLE_COUNT,
            median,
            p5: median,
            p95: median,
            minimum: median,
            mad,
        }
    }

    #[test]
    fn calibration_uses_headroom_but_admission_uses_the_median_target() {
        assert_eq!(
            calibration_target_ns(ACCEPTED_TARGET_SAMPLE_NS).expect("calibration target"),
            40_000_000
        );
        let summary = RuntimeDistributionSummaryU64 {
            sample_count: ACCEPTED_SAMPLE_COUNT,
            median: 20_000_000,
            p5: 19_000_000,
            p95: 21_000_000,
            minimum: 18_000_000,
            mad: 500_000,
        };
        validate_summary_reaches_target(&summary, 1, ACCEPTED_TARGET_SAMPLE_NS)
            .expect("median reaches target");
    }

    fn fake_host() -> RowPlaneHostEnvironment {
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
            release_profile: true,
            thread_affinity_pinned: true,
            pinned_logical_core: Some(0),
        }
    }

    fn synthetic_measurement(
        workload: RowPlaneWorkloadKey,
        policy: RowPlaneRuntimePolicy,
        output_digest: String,
    ) -> RowPlanePolicyMeasurement {
        let (phase_count, operations_per_call, phase_orientations) =
            match (workload.workload, policy) {
                (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::FixedRow) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Row],
                ),
                (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::FixedPlane) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Plane],
                ),
                (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::EagerDual) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Dual],
                ),
                (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::Selected) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Row],
                ),
                (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::FixedRow) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Row],
                ),
                (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::FixedPlane) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Plane],
                ),
                (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::EagerDual) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Dual],
                ),
                (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::Selected) => (
                    1,
                    workload.phase_length,
                    vec![RowPlanePhaseOrientation::Plane],
                ),
                (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::FixedRow) => (
                    2,
                    workload.phase_length * 2,
                    vec![RowPlanePhaseOrientation::Row, RowPlanePhaseOrientation::Row],
                ),
                (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::FixedPlane) => (
                    2,
                    workload.phase_length * 2,
                    vec![
                        RowPlanePhaseOrientation::Plane,
                        RowPlanePhaseOrientation::Plane,
                    ],
                ),
                (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::EagerDual) => (
                    2,
                    workload.phase_length * 2,
                    vec![
                        RowPlanePhaseOrientation::Dual,
                        RowPlanePhaseOrientation::Dual,
                    ],
                ),
                (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::Selected) => (
                    2,
                    workload.phase_length * 2,
                    vec![
                        RowPlanePhaseOrientation::Row,
                        RowPlanePhaseOrientation::Plane,
                    ],
                ),
                (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::FixedRow) => (
                    ALTERNATING_PHASE_COUNT,
                    ALTERNATING_PHASE_COUNT,
                    vec![RowPlanePhaseOrientation::Row; ALTERNATING_PHASE_COUNT],
                ),
                (
                    RowPlaneRuntimeWorkload::AlternatingFailure,
                    RowPlaneRuntimePolicy::FixedPlane,
                ) => (
                    ALTERNATING_PHASE_COUNT,
                    ALTERNATING_PHASE_COUNT,
                    vec![RowPlanePhaseOrientation::Plane; ALTERNATING_PHASE_COUNT],
                ),
                (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::EagerDual) => {
                    (
                        ALTERNATING_PHASE_COUNT,
                        ALTERNATING_PHASE_COUNT,
                        vec![RowPlanePhaseOrientation::Dual; ALTERNATING_PHASE_COUNT],
                    )
                }
                (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::Selected) => {
                    let mut phases = Vec::with_capacity(ALTERNATING_PHASE_COUNT);
                    for _ in 0..(ALTERNATING_PHASE_COUNT / 2) {
                        phases.push(RowPlanePhaseOrientation::Row);
                        phases.push(RowPlanePhaseOrientation::Plane);
                    }
                    (ALTERNATING_PHASE_COUNT, ALTERNATING_PHASE_COUNT, phases)
                }
                (_, RowPlaneRuntimePolicy::Oracle) => unreachable!(),
            };

        let per_op_latency = match (workload.workload, policy) {
            (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::FixedRow) => 80,
            (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::FixedPlane) => 130,
            (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::EagerDual) => 90,
            (RowPlaneRuntimeWorkload::RowLifecycle, RowPlaneRuntimePolicy::Selected) => 80,
            (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::FixedRow) => 140,
            (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::FixedPlane) => 70,
            (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::EagerDual) => 85,
            (RowPlaneRuntimeWorkload::PlaneEligibility, RowPlaneRuntimePolicy::Selected) => 70,
            (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::FixedRow) => 120,
            (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::FixedPlane) => 122,
            (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::EagerDual) => 108,
            (RowPlaneRuntimeWorkload::PhaseShift, RowPlaneRuntimePolicy::Selected) => 95,
            (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::FixedRow) => 110,
            (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::FixedPlane) => 112,
            (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::EagerDual) => 90,
            (RowPlaneRuntimeWorkload::AlternatingFailure, RowPlaneRuntimePolicy::Selected) => 200,
            (_, RowPlaneRuntimePolicy::Oracle) => unreachable!(),
        };

        let exact_cost = match policy {
            RowPlaneRuntimePolicy::FixedRow => RowPlaneExecutionCost {
                phase_count,
                operations_per_call,
                row_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::PlaneEligibility
                ) {
                    0
                } else {
                    u64::try_from(operations_per_call).unwrap_or(u64::MAX)
                },
                plane_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                ) {
                    0
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call).unwrap_or(u64::MAX)
                },
                conversion_count: 0,
                conversion_read_bytes: 0,
                conversion_write_bytes: 0,
                conversion_bytes: 0,
                derived_plane_masks: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::PlaneEligibility
                        | RowPlaneRuntimeWorkload::PhaseShift
                        | RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    if matches!(workload.workload, RowPlaneRuntimeWorkload::RowLifecycle) {
                        0
                    } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                        u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                    } else {
                        u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                    }
                } else {
                    0
                },
                derived_row_reconstructions: 0,
                coherent_counterpart_writes: 0,
                resident_bytes: 64,
                peak_live_bytes: 64,
            },
            RowPlaneRuntimePolicy::FixedPlane => RowPlaneExecutionCost {
                phase_count,
                operations_per_call,
                row_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                ) {
                    u64::try_from(operations_per_call).unwrap_or(u64::MAX)
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                },
                plane_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                ) {
                    0
                } else {
                    u64::try_from(operations_per_call).unwrap_or(u64::MAX)
                },
                conversion_count: 0,
                conversion_read_bytes: 0,
                conversion_write_bytes: 0,
                conversion_bytes: 0,
                derived_plane_masks: 0,
                derived_row_reconstructions: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                        | RowPlaneRuntimeWorkload::PhaseShift
                        | RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    if matches!(workload.workload, RowPlaneRuntimeWorkload::PlaneEligibility) {
                        0
                    } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                        u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                    } else {
                        u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                    }
                } else {
                    0
                },
                coherent_counterpart_writes: 0,
                resident_bytes: 64,
                peak_live_bytes: 64,
            },
            RowPlaneRuntimePolicy::EagerDual => RowPlaneExecutionCost {
                phase_count,
                operations_per_call,
                row_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::PlaneEligibility
                ) {
                    0
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                },
                plane_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                ) {
                    0
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                },
                conversion_count: 0,
                conversion_read_bytes: 0,
                conversion_write_bytes: 0,
                conversion_bytes: 0,
                derived_plane_masks: 0,
                derived_row_reconstructions: 0,
                coherent_counterpart_writes: 32,
                resident_bytes: 128,
                peak_live_bytes: 128,
            },
            RowPlaneRuntimePolicy::Selected => RowPlaneExecutionCost {
                phase_count,
                operations_per_call,
                row_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::PlaneEligibility
                ) {
                    0
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                },
                plane_operations: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::RowLifecycle
                ) {
                    0
                } else if matches!(workload.workload, RowPlaneRuntimeWorkload::PhaseShift) {
                    u64::try_from(workload.phase_length).unwrap_or(u64::MAX)
                } else {
                    u64::try_from(operations_per_call / 2).unwrap_or(u64::MAX)
                },
                conversion_count: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::PhaseShift
                ) {
                    0
                } else if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    u64::try_from(ALTERNATING_PHASE_COUNT - 1).unwrap_or(u64::MAX)
                } else {
                    0
                },
                conversion_read_bytes: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    (ALTERNATING_PHASE_COUNT - 1) * ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES
                } else {
                    0
                },
                conversion_write_bytes: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    (ALTERNATING_PHASE_COUNT - 1) * ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES
                } else {
                    0
                },
                conversion_bytes: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    (ALTERNATING_PHASE_COUNT - 1)
                        * (ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES
                            + ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES)
                } else {
                    0
                },
                derived_plane_masks: 0,
                derived_row_reconstructions: 0,
                coherent_counterpart_writes: 0,
                resident_bytes: 64,
                peak_live_bytes: if matches!(
                    workload.workload,
                    RowPlaneRuntimeWorkload::AlternatingFailure
                ) {
                    128
                } else {
                    64
                },
            },
            RowPlaneRuntimePolicy::Oracle => unreachable!(),
        };

        let total_per_call = u64::try_from(operations_per_call)
            .unwrap_or(u64::MAX)
            .saturating_mul(per_op_latency);

        RowPlanePolicyMeasurement {
            workload,
            policy,
            sample_count: ACCEPTED_SAMPLE_COUNT,
            iterations_per_sample: 1_500_000,
            phase_count,
            operations_per_call,
            phase_orientations,
            preparation_ns_per_call: fake_summary(0, 0),
            conversion_ns_per_call: fake_summary(
                if exact_cost.conversion_count == 0 {
                    0
                } else {
                    20
                },
                0,
            ),
            total_latency_ns_per_call: fake_summary(total_per_call, 1),
            total_latency_ns_per_operation: fake_summary(per_op_latency, 1),
            exact_cost,
            warmup_output_digest: output_digest.clone(),
            retained_output_digest: output_digest,
        }
    }

    fn synthetic_conversion(
        direction: RowPlaneConversionDirection,
    ) -> RowPlaneConversionMeasurement {
        RowPlaneConversionMeasurement {
            direction,
            sample_count: ACCEPTED_SAMPLE_COUNT,
            iterations_per_sample: 1_500_000,
            input_digest: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
                .to_owned(),
            output_digest: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
                .to_owned(),
            read_bytes: ROW_PLANE_RUNTIME_CONVERSION_READ_BYTES,
            write_bytes: ROW_PLANE_RUNTIME_CONVERSION_WRITE_BYTES,
            peak_live_bytes: ROW_PLANE_RUNTIME_CONVERSION_PEAK_LIVE_BYTES,
            latency_ns_per_call: fake_summary(20, 0),
        }
    }

    fn synthetic_full_report() -> RowPlaneRuntimeReport {
        let keys = row_plane_workload_matrix(RowPlaneRuntimeMode::AcceptedRelease);
        let mut measurements = Vec::new();
        for key in &keys {
            let digest = execute_row_plane_workload(*key, RowPlaneRuntimePolicy::FixedRow)
                .expect("trace")
                .output_digest;
            for policy in RowPlaneRuntimePolicy::MEASURED {
                measurements.push(synthetic_measurement(*key, policy, digest.clone()));
            }
        }
        let conversions = vec![
            synthetic_conversion(RowPlaneConversionDirection::RowsToPlanes),
            synthetic_conversion(RowPlaneConversionDirection::PlanesToRows),
        ];
        let oracle_evaluations = compute_oracle_evaluations(
            RowPlaneRuntimeMode::AcceptedRelease,
            &measurements,
            &conversions,
        )
        .expect("oracle");
        let decision =
            compute_bright_spot_decision(RowPlaneRuntimeMode::AcceptedRelease, &measurements)
                .expect("decision");
        let host = fake_host();
        let benchmark_identity = benchmark_identity(
            RowPlaneRuntimeMode::AcceptedRelease,
            &host,
            &measurements,
            &conversions,
            BenchmarkIdentityInputs {
                tool_version: "test",
                source_build_identity:
                    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
                executable_sha256:
                    "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
                build_configuration:
                    "compile_profile=release\ncfg_debug_assertions=false\nPROFILE=release",
                cargo_lock_sha256:
                    "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
            },
        )
        .expect("identity");
        RowPlaneRuntimeReport {
            schema: ROW_PLANE_RUNTIME_SCHEMA_VERSION,
            tool_version: "test",
            source_build_identity:
                "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".to_owned(),
            executable_sha256: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"
                .to_owned(),
            build_configuration:
                "compile_profile=release\ncfg_debug_assertions=false\nPROFILE=release".to_owned(),
            cargo_lock_sha256: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee"
                .to_owned(),
            mode: RowPlaneRuntimeMode::AcceptedRelease,
            acceptance: determine_row_plane_report_acceptance(
                RowPlaneRuntimeMode::AcceptedRelease,
                &host,
                &decision,
                false,
            ),
            benchmark_identity,
            randomized_order_seed: RANDOM_ORDER_SEED_ACCEPTED,
            benchmark_threads: 1,
            warmup_passes: 1,
            required_sample_ns: ACCEPTED_TARGET_SAMPLE_NS,
            host,
            conversions,
            measurements,
            oracle_evaluations,
            decision,
            second_process_ready: false,
            second_process_reference_identity: None,
        }
    }

    #[test]
    fn accepted_report_reproduces_and_rejects_mutations() {
        let report = synthetic_full_report();
        let serialized = serialize_row_plane_runtime_report(&report).expect("serialize");

        let mut reproduced = report.clone();
        reproduced
            .apply_second_process_reproduction(&serialized)
            .expect("self reproduction");
        assert!(reproduced.second_process_ready);
        assert_eq!(reproduced.acceptance, RowPlaneRuntimeAcceptance::Accepted);

        let mut mismatch = report.clone();
        let mutated_identity = serialized.replace(
            "executable_sha256=dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
            "executable_sha256=ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        );
        mismatch
            .apply_second_process_reproduction(&mutated_identity)
            .expect("mismatch parsed");
        assert!(!mismatch.second_process_ready);
        assert!(matches!(
            mismatch.acceptance,
            RowPlaneRuntimeAcceptance::Held { .. }
        ));

        let mutated_decision =
            serialized.replace("selected_bright_spot=true", "selected_bright_spot=false");
        let mut stale = report.clone();
        assert!(stale
            .apply_second_process_reproduction(&mutated_decision)
            .is_err());
    }
}
