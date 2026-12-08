#![allow(
    clippy::assigning_clones,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::match_same_arms,
    clippy::needless_borrows_for_generic_args,
    clippy::similar_names,
    clippy::struct_field_names,
    clippy::too_many_arguments,
    clippy::too_many_lines,
    clippy::vec_init_then_push
)]

//! Synthetic native-operator circuit reference for the WP-SQ-064 contract.

use crate::{
    simulate_scalar_collapse_control, simulate_squaresistor_vector_sweep,
    synthetic_balanced_squaresistor_packet, AlphaPowerChannelParameters,
    AlphaPowerDriveCoefficient, Capacitance, Energy, KelvinPerWatt, Power, Ratio, Resistance,
    SquaresistorCompactError, SquaresistorControlMode, SquaresistorParameterPacket,
    SquaresistorScalarCollapseSweep, SquaresistorState, SquaresistorTransition,
    SquaresistorVectorSweep, Time,
};
use std::collections::{BTreeMap, BTreeSet};
use std::convert::TryFrom;
use std::error::Error;
use std::fmt;
use std::fmt::Write;

const REPORT_SCHEMA: &str = "squarebit-native-operators-v1";
const SWEEP_FACTORS: [f64; 4] = [0.5, 1.0, 1.5, 2.0];

type NativeResult<T> = Result<T, SquarebitNativeOperatorError>;

macro_rules! finite_native_unit {
    ($name:ident, $getter:ident, finite) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            #[must_use]
            pub const fn $getter(self) -> f64 {
                self.0
            }

            #[must_use]
            pub const fn zero() -> Self {
                Self(0.0)
            }
        }

        impl TryFrom<f64> for $name {
            type Error = SquarebitNativeOperatorError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_native_finite(stringify!($name), value)?;
                Ok(Self(value))
            }
        }
    };
    ($name:ident, $getter:ident, nonnegative) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            #[must_use]
            pub const fn $getter(self) -> f64 {
                self.0
            }

            #[must_use]
            pub const fn zero() -> Self {
                Self(0.0)
            }
        }

        impl TryFrom<f64> for $name {
            type Error = SquarebitNativeOperatorError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_native_nonnegative(stringify!($name), value)?;
                Ok(Self(value))
            }
        }
    };
    ($name:ident, $getter:ident, positive) => {
        #[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            #[must_use]
            pub const fn $getter(self) -> f64 {
                self.0
            }
        }

        impl TryFrom<f64> for $name {
            type Error = SquarebitNativeOperatorError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_native_positive(stringify!($name), value)?;
                Ok(Self(value))
            }
        }
    };
}

finite_native_unit!(Length, meters, nonnegative);
finite_native_unit!(Area, square_meters, nonnegative);

/// Typed validation, report, or network failure.
#[derive(Clone, Debug)]
pub enum SquarebitNativeOperatorError {
    CompactModel(SquaresistorCompactError),
    InvalidUnit {
        quantity: &'static str,
        value: f64,
        expectation: &'static str,
    },
    InvalidPacket {
        parameter: String,
        reason: String,
    },
    InvalidOperatorInput {
        operator: &'static str,
        reason: String,
    },
    InvalidTruthTable {
        operator: &'static str,
        reason: String,
    },
    InvalidTransitionLedger {
        operator: &'static str,
        reason: String,
    },
    InvalidNetwork {
        operator: &'static str,
        candidate: &'static str,
        reason: String,
    },
    InvalidRatioDenominator {
        operator: &'static str,
        candidate: &'static str,
        metric: &'static str,
        value: f64,
    },
}

impl fmt::Display for SquarebitNativeOperatorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CompactModel(error) => error.fmt(formatter),
            Self::InvalidUnit {
                quantity,
                value,
                expectation,
            } => write!(
                formatter,
                "{quantity}={value} is invalid; expected {expectation}"
            ),
            Self::InvalidPacket { parameter, reason } => {
                write!(formatter, "{parameter} is invalid: {reason}")
            }
            Self::InvalidOperatorInput { operator, reason } => {
                write!(
                    formatter,
                    "{operator} received an invalid input shape: {reason}"
                )
            }
            Self::InvalidTruthTable { operator, reason } => {
                write!(formatter, "{operator} truth table is invalid: {reason}")
            }
            Self::InvalidTransitionLedger { operator, reason } => {
                write!(
                    formatter,
                    "{operator} transition ledger is invalid: {reason}"
                )
            }
            Self::InvalidNetwork {
                operator,
                candidate,
                reason,
            } => write!(
                formatter,
                "{operator} candidate {candidate} has an invalid circuit network: {reason}"
            ),
            Self::InvalidRatioDenominator {
                operator,
                candidate,
                metric,
                value,
            } => write!(
                formatter,
                "{operator} candidate {candidate} has an invalid {metric} denominator: {value:.6e}"
            ),
        }
    }
}

impl Error for SquarebitNativeOperatorError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::CompactModel(error) => Some(error),
            _ => None,
        }
    }
}

impl From<SquaresistorCompactError> for SquarebitNativeOperatorError {
    fn from(error: SquaresistorCompactError) -> Self {
        Self::CompactModel(error)
    }
}

/// Required D1 operator library.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SquarebitNativeOperator {
    BufXy,
    NotXy,
    AndXy,
    OrXy,
    XorXy,
    FlipX,
    FlipY,
    Swap,
    RotR,
    RotL,
    CflipXFromY,
    CflipYFromX,
    MuxXy,
    CmpXy,
}

impl SquarebitNativeOperator {
    pub const ALL: [Self; 14] = [
        Self::BufXy,
        Self::NotXy,
        Self::AndXy,
        Self::OrXy,
        Self::XorXy,
        Self::FlipX,
        Self::FlipY,
        Self::Swap,
        Self::RotR,
        Self::RotL,
        Self::CflipXFromY,
        Self::CflipYFromX,
        Self::MuxXy,
        Self::CmpXy,
    ];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::BufXy => "BUF.XY",
            Self::NotXy => "NOT.XY",
            Self::AndXy => "AND.XY",
            Self::OrXy => "OR.XY",
            Self::XorXy => "XOR.XY",
            Self::FlipX => "FLIP.X",
            Self::FlipY => "FLIP.Y",
            Self::Swap => "SWAP",
            Self::RotR => "ROT.R",
            Self::RotL => "ROT.L",
            Self::CflipXFromY => "CFLIP.X<-Y",
            Self::CflipYFromX => "CFLIP.Y<-X",
            Self::MuxXy => "MUX.XY",
            Self::CmpXy => "CMP.XY",
        }
    }

    #[must_use]
    pub const fn declared_output_kind(self) -> SignalKind {
        match self {
            Self::CmpXy => SignalKind::Scalar,
            _ => SignalKind::Vector,
        }
    }

    /// Evaluates the exact declared operator semantics.
    ///
    /// # Errors
    ///
    /// Returns an error when the input shape does not match the operator arity.
    pub fn evaluate(self, input: &NativeOperatorInput) -> NativeResult<NativeOperatorOutput> {
        match (self, input) {
            (Self::BufXy | Self::Swap, NativeOperatorInput::Unary { input }) => {
                Ok(NativeOperatorOutput::Vector(match self {
                    Self::BufXy => *input,
                    Self::Swap => input.swapped(),
                    _ => unreachable!("guarded by the match arm"),
                }))
            }
            (Self::NotXy, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    !x, !y,
                )))
            }
            (Self::FlipX, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    !x, y,
                )))
            }
            (Self::FlipY, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    x, !y,
                )))
            }
            (Self::RotR, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    y,
                    x ^ true,
                )))
            }
            (Self::RotL, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    y ^ true,
                    x,
                )))
            }
            (Self::CflipXFromY, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    x ^ y,
                    y,
                )))
            }
            (Self::CflipYFromX, NativeOperatorInput::Unary { input }) => {
                let (x, y) = input.bits();
                Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                    x,
                    y ^ x,
                )))
            }
            (
                Self::AndXy | Self::OrXy | Self::XorXy | Self::CmpXy,
                NativeOperatorInput::Binary { left, right },
            ) => {
                let (left_x, left_y) = left.bits();
                let (right_x, right_y) = right.bits();
                match self {
                    Self::AndXy => Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                        left_x & right_x,
                        left_y & right_y,
                    ))),
                    Self::OrXy => Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                        left_x | right_x,
                        left_y | right_y,
                    ))),
                    Self::XorXy => Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                        left_x ^ right_x,
                        left_y ^ right_y,
                    ))),
                    Self::CmpXy => Ok(NativeOperatorOutput::Scalar(left == right)),
                    _ => unreachable!("guarded by the match arm"),
                }
            }
            (
                Self::MuxXy,
                NativeOperatorInput::Mux {
                    when_zero,
                    when_one,
                    select,
                },
            ) => Ok(NativeOperatorOutput::Vector(if *select {
                *when_one
            } else {
                *when_zero
            })),
            _ => Err(SquarebitNativeOperatorError::InvalidOperatorInput {
                operator: self.label(),
                reason: format!("expected {}", operator_input_shape(self)),
            }),
        }
    }
}

/// One typed operator input case.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NativeOperatorInput {
    Unary {
        input: SquaresistorState,
    },
    Binary {
        left: SquaresistorState,
        right: SquaresistorState,
    },
    Mux {
        when_zero: SquaresistorState,
        when_one: SquaresistorState,
        select: bool,
    },
}

impl NativeOperatorInput {
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Unary { input } => format!("a={}", input.label()),
            Self::Binary { left, right } => {
                format!("a={},b={}", left.label(), right.label())
            }
            Self::Mux {
                when_zero,
                when_one,
                select,
            } => format!(
                "d0={},d1={},sel={}",
                when_zero.label(),
                when_one.label(),
                u8::from(select)
            ),
        }
    }
}

/// One typed operator output case.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NativeOperatorOutput {
    Vector(SquaresistorState),
    Scalar(bool),
}

impl NativeOperatorOutput {
    #[must_use]
    pub fn label(self) -> String {
        match self {
            Self::Vector(state) => state.label().to_owned(),
            Self::Scalar(bit) => u8::from(bit).to_string(),
        }
    }
}

/// One exact truth-table row.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorTruthTableEntry {
    pub input: NativeOperatorInput,
    pub output: NativeOperatorOutput,
}

/// One directed input transition whose declared output changes.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorInputTransition {
    pub from: NativeOperatorInput,
    pub to: NativeOperatorInput,
    pub expected_output_from: NativeOperatorOutput,
    pub expected_output_to: NativeOperatorOutput,
}

/// Logical implementation families and required negative controls.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum OperatorImplementationKind {
    VectorSquaresistor,
    IdealZeroCouplingVector,
    ConventionalSeparateLanes,
    ConventionalPacked,
    ConventionalFactored,
    NegativeNoAreaSharingVector,
    NegativeDuplicatedSenseRouting,
    NegativeRouteCoupledZeroDevice,
    NegativeScalarDualGate,
    NegativeThroughputClockRegression,
    NegativeSwapRoutingDominated,
}

impl OperatorImplementationKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VectorSquaresistor => "vector-squaresistor",
            Self::IdealZeroCouplingVector => "ideal-zero-coupling-vector",
            Self::ConventionalSeparateLanes => "conventional-separate-lanes",
            Self::ConventionalPacked => "conventional-packed",
            Self::ConventionalFactored => "conventional-factored",
            Self::NegativeNoAreaSharingVector => "negative-no-area-sharing-vector",
            Self::NegativeDuplicatedSenseRouting => "negative-duplicated-sense-routing",
            Self::NegativeRouteCoupledZeroDevice => "negative-route-coupled-zero-device",
            Self::NegativeScalarDualGate => "negative-scalar-dual-gate",
            Self::NegativeThroughputClockRegression => "negative-throughput-clock-regression",
            Self::NegativeSwapRoutingDominated => "negative-swap-routing-dominated",
        }
    }

    #[must_use]
    pub const fn native_claim(self) -> bool {
        !matches!(
            self,
            Self::ConventionalSeparateLanes | Self::ConventionalPacked | Self::ConventionalFactored
        )
    }
}

/// Typed signal domain for ports and nets.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SignalKind {
    Scalar,
    Vector,
}

impl SignalKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            Self::Vector => "vector",
        }
    }
}

/// Port direction in the circuit graph.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum PortDirection {
    Input,
    Output,
}

impl PortDirection {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
        }
    }
}

/// Net visibility relative to the cell boundary.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NetBoundary {
    External,
    Internal,
}

impl NetBoundary {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::External => "external",
            Self::Internal => "internal",
        }
    }
}

/// One typed circuit port.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCircuitPort {
    pub name: String,
    pub direction: PortDirection,
    pub signal_kind: SignalKind,
    pub net: String,
}

/// One instance family in the effective-arc network.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NativeCircuitInstanceKind {
    VectorLogicCore,
    ScalarLogicCluster,
    BoundaryUnpack,
    BoundaryPack,
    VectorClassifier,
    ScalarClassifier,
}

impl NativeCircuitInstanceKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VectorLogicCore => "vector-logic-core",
            Self::ScalarLogicCluster => "scalar-logic-cluster",
            Self::BoundaryUnpack => "boundary-unpack",
            Self::BoundaryPack => "boundary-pack",
            Self::VectorClassifier => "vector-classifier",
            Self::ScalarClassifier => "scalar-classifier",
        }
    }
}

/// One pin connection on an instance.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCircuitPin {
    pub name: String,
    pub direction: PortDirection,
    pub signal_kind: SignalKind,
    pub net: String,
}

/// One effective-arc instance.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCircuitInstance {
    pub name: String,
    pub kind: NativeCircuitInstanceKind,
    pub vector_devices: u32,
    pub conventional_transistors: u32,
    pub pins: Vec<NativeCircuitPin>,
}

/// One typed net.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCircuitNet {
    pub name: String,
    pub signal_kind: SignalKind,
    pub boundary: NetBoundary,
    pub load_capacitance: Capacitance,
    pub paired_load_capacitance: Option<Capacitance>,
}

/// One routed segment retained in the effective network.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeRouteSegment {
    pub name: String,
    pub net: String,
    pub length: Length,
    pub capacitance: Capacitance,
    pub delay: Time,
    pub crossings: u32,
    pub buffers: u32,
    pub shared_name: Option<String>,
}

/// One output classifier.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum NativeOutputClassifierKind {
    VectorThreshold,
    ScalarThreshold,
    ScalarEquality,
    ScalarCollapse,
}

impl NativeOutputClassifierKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::VectorThreshold => "vector-threshold",
            Self::ScalarThreshold => "scalar-threshold",
            Self::ScalarEquality => "scalar-equality",
            Self::ScalarCollapse => "scalar-collapse",
        }
    }
}

/// One output classifier edge.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOutputClassifier {
    pub name: String,
    pub kind: NativeOutputClassifierKind,
    pub input_net: String,
    pub output_net: String,
}

/// One named shared element.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SharedElementKind {
    SharedSource,
    SharedBody,
    SharedThermal,
    SharedRoute,
    SharedSelect,
    SharedSense,
}

impl SharedElementKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SharedSource => "shared-source",
            Self::SharedBody => "shared-body",
            Self::SharedThermal => "shared-thermal",
            Self::SharedRoute => "shared-route",
            Self::SharedSelect => "shared-select",
            Self::SharedSense => "shared-sense",
        }
    }
}

/// One shared element and the members charging it.
#[derive(Clone, Debug, PartialEq)]
pub struct NamedSharedElement {
    pub name: String,
    pub kind: SharedElementKind,
    pub members: Vec<String>,
}

/// One typed directed circuit network.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCircuitNetwork {
    pub operator: SquarebitNativeOperator,
    pub candidate: OperatorImplementationKind,
    pub ports: Vec<NativeCircuitPort>,
    pub instances: Vec<NativeCircuitInstance>,
    pub nets: Vec<NativeCircuitNet>,
    pub routes: Vec<NativeRouteSegment>,
    pub classifiers: Vec<NativeOutputClassifier>,
    pub shared_elements: Vec<NamedSharedElement>,
    pub external_scalar_boundary_nets: usize,
}

/// One packet of declared synthetic effective-circuit coefficients.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorSyntheticCoefficients {
    pub vector_device_area: Area,
    pub scalar_transistor_area: Area,
    pub vector_classifier_area: Area,
    pub route_segment_area: Area,
    pub local_route_length: Length,
    pub cross_route_length: Length,
    pub route_segment_delay: Time,
    pub route_crossing_delay: Time,
    pub route_buffer_delay: Time,
    pub load_delay_coefficient: Time,
    pub select_path_delay: Time,
    pub route_segment_energy: Energy,
    pub route_buffer_energy: Energy,
    pub vector_classifier_delay: Time,
    pub scalar_classifier_delay: Time,
    pub vector_classifier_energy: Energy,
    pub scalar_classifier_energy: Energy,
    pub scalar_transistor_switch_energy: Energy,
    pub vector_classifier_leakage_power: Power,
    pub vector_leakage_power: Power,
    pub scalar_leakage_power: Power,
    pub route_leakage_power: Power,
    pub output_vector_slew: Time,
    pub output_scalar_slew: Time,
    pub internal_slew: Time,
    pub vector_area_sharing_credit: Ratio,
    pub packed_area_sharing_credit: Ratio,
    pub factored_area_sharing_credit: Ratio,
    pub route_coupling_disturbance: Ratio,
    pub route_coupling_delay_penalty: Ratio,
    pub drive_delay_sensitivity: Ratio,
    pub drive_area_sensitivity: Ratio,
    pub output_load_limit: Capacitance,
    pub select_input_capacitance: Capacitance,
    pub select_path_energy: Energy,
}

/// One full typed D1 reference packet.
#[derive(Clone, Debug, PartialEq)]
pub struct SquarebitNativeOperatorPacket {
    pub profile_id: String,
    pub profile_summary: String,
    pub provenance_note: String,
    pub synthetic: bool,
    pub compact_packet: SquaresistorParameterPacket,
    pub coefficients: NativeOperatorSyntheticCoefficients,
}

/// One input pin capacitance report.
#[derive(Clone, Debug, PartialEq)]
pub struct PinCapacitance {
    pub pin: String,
    pub signal_kind: SignalKind,
    pub capacitance: Capacitance,
}

/// One output load/drive profile.
#[derive(Clone, Debug, PartialEq)]
pub struct OutputLoadProfile {
    pub x: Option<Capacitance>,
    pub y: Option<Capacitance>,
    pub scalar: Option<Capacitance>,
    pub limit: Capacitance,
}

/// One routing estimate.
#[derive(Clone, Debug, PartialEq)]
pub struct RouteEstimate {
    pub total_length: Length,
    pub total_area: Area,
    pub route_segments: u32,
    pub cross_route_segments: u32,
    pub route_buffers: u32,
    pub crossings: u32,
}

/// One device/transistor count vector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ImplementationCounts {
    pub vector_devices: u32,
    pub conventional_transistors: u32,
    pub vector_classifiers: u32,
    pub scalar_classifiers: u32,
}

/// One compact-arc provenance edge.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeCompactArcTrace {
    pub compact_profile_id: String,
    pub compact_control: SquaresistorControlMode,
    pub source_transition: Option<SquaresistorTransition>,
    pub scenario_coupling_scale: Ratio,
    pub scenario_load_scale: Ratio,
    pub scenario_route_scale: Ratio,
    pub scenario_drive_scale: Ratio,
    pub note: String,
}

/// One characterized transition over the operator input domain.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorTransitionReport {
    pub transition_id: String,
    pub input_from: NativeOperatorInput,
    pub input_to: NativeOperatorInput,
    pub expected_output_from: NativeOperatorOutput,
    pub expected_output_to: NativeOperatorOutput,
    pub observed_output_from: NativeOperatorOutput,
    pub observed_output_to: NativeOperatorOutput,
    pub observed_output_changes: bool,
    pub x_delay: Option<Time>,
    pub y_delay: Option<Time>,
    pub output_delay: Option<Time>,
    pub critical_output_slew: Option<Time>,
    pub internal_slew: Time,
    pub dynamic_energy: Energy,
    pub leakage_energy: Energy,
    pub simultaneous_switching_penalty: Ratio,
    pub cross_disturbance: Ratio,
    pub temporary_invalid_vector: bool,
    pub compact_trace: NativeCompactArcTrace,
}

/// One summarized implementation result.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorSummary {
    pub latency: Time,
    pub clock_period: Time,
    pub throughput_vectors_per_cycle: Ratio,
    pub issue_interval_cycles: Ratio,
    pub area: Area,
    pub dynamic_energy: Energy,
    pub leakage_energy: Energy,
    pub total_energy: Energy,
    pub input_capacitance: Vec<PinCapacitance>,
    pub output_load: OutputLoadProfile,
    pub route: RouteEstimate,
    pub counts: ImplementationCounts,
    pub simultaneous_switching_penalty: Ratio,
    pub max_cross_disturbance: Ratio,
    pub temporary_invalid_transitions: usize,
}

/// Ratios versus the authoritative owner baseline for one operator.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorRatios {
    pub baseline_candidate: OperatorImplementationKind,
    pub latency_ratio: Ratio,
    pub throughput_ratio: Ratio,
    pub area_ratio: Ratio,
    pub energy_ratio: Ratio,
}

/// Native-admission outcome for one candidate.
#[derive(Clone, Debug, PartialEq)]
pub enum NativeAdmission {
    Admitted,
    ControlBaseline,
    Rejected { reason: String },
}

/// One characterized implementation candidate.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeOperatorImplementationReport {
    pub candidate: OperatorImplementationKind,
    pub purpose: String,
    pub compact_profile_id: String,
    pub compact_control: SquaresistorControlMode,
    pub supports_declared_contract: bool,
    pub native_admission: NativeAdmission,
    pub summary: NativeOperatorSummary,
    pub ratios: NativeOperatorRatios,
    pub transitions: Vec<NativeOperatorTransitionReport>,
    pub network: NativeCircuitNetwork,
}

/// Nominal Pareto frontier over latency, throughput, area, and energy.
#[derive(Clone, Debug, PartialEq)]
pub struct ParetoClassification {
    pub frontier: Vec<OperatorImplementationKind>,
    pub dominated: Vec<OperatorImplementationKind>,
}

/// One sweep dimension retained in the break-even report.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SweepDimension {
    Coupling,
    Load,
    Route,
    Drive,
}

impl SweepDimension {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Coupling => "coupling",
            Self::Load => "load",
            Self::Route => "route",
            Self::Drive => "drive",
        }
    }
}

/// One candidate summary retained at one sweep point.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeSweepCandidatePoint {
    pub candidate: OperatorImplementationKind,
    pub latency: Time,
    pub throughput_vectors_per_cycle: Ratio,
    pub area: Area,
    pub total_energy: Energy,
    pub frontier_member: bool,
    pub ratios: NativeOperatorRatios,
}

/// One sweep point over a single factor.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeSweepPoint {
    pub factor: Ratio,
    pub frontier: Vec<OperatorImplementationKind>,
    pub candidates: Vec<NativeSweepCandidatePoint>,
}

/// Boundary neutral-or-better sweep points for one candidate.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeBreakEvenSummary {
    pub candidate: OperatorImplementationKind,
    pub latency_neutral_or_better: Option<Ratio>,
    pub throughput_neutral_or_better: Option<Ratio>,
    pub area_neutral_or_better: Option<Ratio>,
    pub energy_neutral_or_better: Option<Ratio>,
    pub frontier_entry: Option<Ratio>,
}

/// One whole sweep across one dimension.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeSweepAnalysis {
    pub dimension: SweepDimension,
    pub points: Vec<NativeSweepPoint>,
    pub break_even: Vec<NativeBreakEvenSummary>,
}

/// One complete operator admission record.
#[derive(Clone, Debug, PartialEq)]
pub struct SquarebitNativeOperatorReference {
    pub operator: SquarebitNativeOperator,
    pub declared_output_kind: SignalKind,
    pub truth_table: Vec<NativeOperatorTruthTableEntry>,
    pub input_transitions: Vec<NativeOperatorInputTransition>,
    pub baseline_candidate: OperatorImplementationKind,
    pub implementations: Vec<NativeOperatorImplementationReport>,
    pub nominal_pareto: ParetoClassification,
    pub sweeps: Vec<NativeSweepAnalysis>,
}

/// One canonical provenance-bearing D1 report.
#[derive(Clone, Debug, PartialEq)]
pub struct SquarebitNativeOperatorReport {
    pub schema: String,
    pub tool_version: String,
    pub evidence_state: String,
    pub wave_id: String,
    pub compact_wave_id: String,
    pub governing_circuit_spec: String,
    pub governing_compact_spec: String,
    pub claim_boundary: String,
    pub synthetic_notice: String,
    pub packet: SquarebitNativeOperatorPacket,
    pub operators: Vec<SquarebitNativeOperatorReference>,
}

#[derive(Clone, Copy, Debug)]
struct ScenarioFactors {
    coupling: f64,
    load: f64,
    route: f64,
    drive: f64,
}

#[derive(Clone, Debug)]
struct ScenarioModel {
    factors: ScenarioFactors,
    compact_packet: SquaresistorParameterPacket,
    coupled: SquaresistorVectorSweep,
    ideal: SquaresistorVectorSweep,
    packed: SquaresistorVectorSweep,
    separate: SquaresistorVectorSweep,
    scalar: SquaresistorScalarCollapseSweep,
}

impl ScenarioModel {
    fn sweep(&self, control: SquaresistorControlMode) -> &SquaresistorVectorSweep {
        match control {
            SquaresistorControlMode::CoupledVectorDevice => &self.coupled,
            SquaresistorControlMode::IndependentPair => &self.ideal,
            SquaresistorControlMode::SharedInfrastructureNoCrossGate => &self.packed,
            SquaresistorControlMode::MatchedSeparateTransistors => &self.separate,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum OperatorFamily {
    Unary,
    Binary,
    Mux,
    Compare,
}

#[derive(Clone, Copy, Debug)]
struct OperatorProfile {
    family: OperatorFamily,
    vector_logic_depth: u32,
    separate_logic_depth: u32,
    packed_logic_depth: u32,
    factored_logic_depth: u32,
    vector_device_instances: u32,
    separate_logic_transistors: u32,
    packed_logic_transistors: u32,
    factored_logic_transistors: u32,
    vector_route_segments: u32,
    ordinary_route_segments: u32,
    cross_route_segments: u32,
    route_buffers: u32,
    input_vector_ports: u32,
    vector_issue_interval: u32,
    separate_issue_interval: u32,
    packed_issue_interval: u32,
    factored_issue_interval: u32,
}

#[derive(Clone, Copy, Debug)]
enum SharingCredit {
    None,
    Vector,
    Packed,
    Factored,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ObservedOutputMode {
    DeclaredContract,
    ScalarCollapse,
}

#[derive(Clone, Debug)]
struct CandidateBlueprint {
    kind: OperatorImplementationKind,
    base_control: SquaresistorControlMode,
    logic_depth: u32,
    vector_device_instances: u32,
    logic_transistors: u32,
    vector_classifier_count: u32,
    scalar_classifier_count: u32,
    boundary_unpack_instances: u32,
    boundary_pack_instances: u32,
    external_scalar_boundary_nets: usize,
    route_segments: u32,
    cross_route_segments: u32,
    route_buffers: u32,
    issue_interval_cycles: u32,
    sharing_credit: SharingCredit,
    observed_output_mode: ObservedOutputMode,
    route_coupling_only: bool,
    clock_regression: bool,
}

/// Returns the exhaustive truth table for one operator.
///
/// # Errors
///
/// Returns an error when the generated table violates the declared domain.
pub fn enumerate_squarebit_native_truth_table(
    operator: SquarebitNativeOperator,
) -> NativeResult<Vec<NativeOperatorTruthTableEntry>> {
    let table = enumerate_inputs(operator)
        .into_iter()
        .map(|input| {
            Ok(NativeOperatorTruthTableEntry {
                output: operator.evaluate(&input)?,
                input,
            })
        })
        .collect::<NativeResult<Vec<_>>>()?;
    validate_truth_table(operator, &table)?;
    Ok(table)
}

/// Returns every directed input transition whose declared output changes.
///
/// # Errors
///
/// Returns an error when the generated ledger is incomplete or duplicated.
pub fn enumerate_squarebit_native_input_transitions(
    operator: SquarebitNativeOperator,
) -> NativeResult<Vec<NativeOperatorInputTransition>> {
    let truth_table = enumerate_squarebit_native_truth_table(operator)?;
    let transitions = enumerate_transitions_from_truth_table(operator, &truth_table)?;
    validate_input_transitions(operator, &transitions, &truth_table)?;
    Ok(transitions)
}

/// Builds the fixed synthetic D1 reference packet.
///
/// # Panics
///
/// Panics only if one of the hard-coded synthetic constants stops satisfying
/// the local typed-unit validators.
#[must_use]
pub fn synthetic_squarebit_native_operator_packet() -> SquarebitNativeOperatorPacket {
    SquarebitNativeOperatorPacket {
        profile_id: "synthetic-native-operators-balanced".to_owned(),
        profile_summary:
            "synthetic effective-arc vector-operator packet derived from the balanced WP-SQ-062 compact packet"
                .to_owned(),
        provenance_note:
            "synthetic simulated operator packet; derived from WP-SQ-062 compact sweeps plus declared synthetic circuit coefficients"
                .to_owned(),
        synthetic: true,
        compact_packet: synthetic_balanced_squaresistor_packet(),
        coefficients: NativeOperatorSyntheticCoefficients {
            vector_device_area: Area::try_from(2.10e-12).expect("constant is valid"),
            scalar_transistor_area: Area::try_from(1.60e-13).expect("constant is valid"),
            vector_classifier_area: Area::try_from(5.50e-13).expect("constant is valid"),
            route_segment_area: Area::try_from(2.20e-13).expect("constant is valid"),
            local_route_length: Length::try_from(1.80e-6).expect("constant is valid"),
            cross_route_length: Length::try_from(4.60e-6).expect("constant is valid"),
            route_segment_delay: Time::try_from(4.50e-12).expect("constant is valid"),
            route_crossing_delay: Time::try_from(1.40e-12).expect("constant is valid"),
            route_buffer_delay: Time::try_from(2.20e-12).expect("constant is valid"),
            load_delay_coefficient: Time::try_from(2.80e-12).expect("constant is valid"),
            select_path_delay: Time::try_from(4.10e-12).expect("constant is valid"),
            route_segment_energy: Energy::try_from(8.50e-16).expect("constant is valid"),
            route_buffer_energy: Energy::try_from(3.20e-16).expect("constant is valid"),
            vector_classifier_delay: Time::try_from(6.50e-12).expect("constant is valid"),
            scalar_classifier_delay: Time::try_from(3.80e-12).expect("constant is valid"),
            vector_classifier_energy: Energy::try_from(1.15e-15).expect("constant is valid"),
            scalar_classifier_energy: Energy::try_from(6.50e-16).expect("constant is valid"),
            scalar_transistor_switch_energy: Energy::try_from(9.50e-17)
                .expect("constant is valid"),
            vector_classifier_leakage_power: Power::try_from(1.20e-8)
                .expect("constant is valid"),
            vector_leakage_power: Power::try_from(2.40e-7).expect("constant is valid"),
            scalar_leakage_power: Power::try_from(9.00e-10).expect("constant is valid"),
            route_leakage_power: Power::try_from(2.50e-9).expect("constant is valid"),
            output_vector_slew: Time::try_from(9.00e-12).expect("constant is valid"),
            output_scalar_slew: Time::try_from(6.20e-12).expect("constant is valid"),
            internal_slew: Time::try_from(5.00e-12).expect("constant is valid"),
            vector_area_sharing_credit: Ratio::try_from(0.24).expect("constant is valid"),
            packed_area_sharing_credit: Ratio::try_from(0.11).expect("constant is valid"),
            factored_area_sharing_credit: Ratio::try_from(0.18).expect("constant is valid"),
            route_coupling_disturbance: Ratio::try_from(0.085).expect("constant is valid"),
            route_coupling_delay_penalty: Ratio::try_from(0.07).expect("constant is valid"),
            drive_delay_sensitivity: Ratio::try_from(0.42).expect("constant is valid"),
            drive_area_sensitivity: Ratio::try_from(0.35).expect("constant is valid"),
            output_load_limit: Capacitance::try_from(3.60e-15).expect("constant is valid"),
            select_input_capacitance: Capacitance::try_from(3.20e-16)
                .expect("constant is valid"),
            select_path_energy: Energy::try_from(4.20e-16).expect("constant is valid"),
        },
    }
}

/// Analyzes every required operator over the supplied packet.
///
/// # Errors
///
/// Returns an error for invalid synthetic coefficients, incomplete ledgers,
/// invalid networks, denominator collapse, or any propagated D0 nonconvergence.
pub fn analyze_squarebit_native_operators(
    packet: &SquarebitNativeOperatorPacket,
) -> NativeResult<SquarebitNativeOperatorReport> {
    validate_native_packet(packet)?;
    let nominal_scenario = build_scenario_model(
        packet,
        ScenarioFactors {
            coupling: 1.0,
            load: 1.0,
            route: 1.0,
            drive: 1.0,
        },
    )?;
    let sweep_scenarios = build_sweep_scenarios(packet)?;

    let mut operators = Vec::with_capacity(SquarebitNativeOperator::ALL.len());
    for operator in SquarebitNativeOperator::ALL {
        let truth_table = enumerate_squarebit_native_truth_table(operator)?;
        let input_transitions = enumerate_squarebit_native_input_transitions(operator)?;
        let implementations = build_operator_implementations(
            packet,
            operator,
            &truth_table,
            &input_transitions,
            &nominal_scenario,
        )?;
        let baseline_candidate = select_strongest_ordinary_candidate(&implementations)?;
        let nominal_pareto = classify_pareto(&implementations);
        let sweeps = build_operator_sweeps(packet, operator, &sweep_scenarios)?;
        operators.push(SquarebitNativeOperatorReference {
            operator,
            declared_output_kind: operator.declared_output_kind(),
            truth_table,
            input_transitions,
            baseline_candidate,
            implementations,
            nominal_pareto,
            sweeps,
        });
    }

    Ok(SquarebitNativeOperatorReport {
        schema: REPORT_SCHEMA.to_owned(),
        tool_version: env!("CARGO_PKG_VERSION").to_owned(),
        evidence_state: "simulated".to_owned(),
        wave_id: "WP-SQ-064".to_owned(),
        compact_wave_id: "WP-SQ-062".to_owned(),
        governing_circuit_spec: "specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md".to_owned(),
        governing_compact_spec: "specs/SQUARESISTOR-COMPACT-MODEL.md".to_owned(),
        claim_boundary:
            "synthetic effective-arc operator network only; not SPICE, TCAD, layout signoff, or silicon performance proof"
                .to_owned(),
        synthetic_notice:
            "synthetic operator coefficients and simulated compact packets only; no fabricated silicon measurements or process claims"
                .to_owned(),
        packet: packet.clone(),
        operators,
    })
}

/// Builds the fixed WP-SQ-064 synthetic report.
///
/// # Errors
///
/// Returns an error for any invalid coefficient, incomplete operator evidence,
/// invalid network, or propagated D0 nonconvergence.
pub fn generate_squarebit_native_operator_reference_report(
) -> NativeResult<SquarebitNativeOperatorReport> {
    analyze_squarebit_native_operators(&synthetic_squarebit_native_operator_packet())
}

/// Serializes one D1 report to the canonical tracked text format.
///
/// # Errors
///
/// Returns an error for any ratio or derived summary overflow retained during
/// report construction.
pub fn serialize_squarebit_native_operator_report(
    report: &SquarebitNativeOperatorReport,
) -> NativeResult<String> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema).expect("writing to String cannot fail");
    writeln!(output, "tool_version={}", report.tool_version)
        .expect("writing to String cannot fail");
    writeln!(output, "wave_id={}", report.wave_id).expect("writing to String cannot fail");
    writeln!(output, "compact_wave_id={}", report.compact_wave_id)
        .expect("writing to String cannot fail");
    writeln!(output, "evidence_state={}", report.evidence_state)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "governing_circuit_spec={}",
        report.governing_circuit_spec
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "governing_compact_spec={}",
        report.governing_compact_spec
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "claim_boundary={}",
        encode_value(&report.claim_boundary)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "synthetic_notice={}",
        encode_value(&report.synthetic_notice)
    )
    .expect("writing to String cannot fail");
    write_packet_header(&mut output, &report.packet);
    writeln!(output, "operator_count={}", report.operators.len())
        .expect("writing to String cannot fail");
    for operator in &report.operators {
        write_operator_reference(&mut output, operator);
    }
    Ok(output)
}

fn write_packet_header(output: &mut String, packet: &SquarebitNativeOperatorPacket) {
    writeln!(output, "[packet={}]", encode_value(&packet.profile_id))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "packet_profile_summary={}",
        encode_value(&packet.profile_summary)
    )
    .expect("writing to String cannot fail");
    writeln!(output, "packet_synthetic={}", packet.synthetic)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "packet_provenance_note={}",
        encode_value(&packet.provenance_note)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_profile_id={}",
        encode_value(&packet.compact_packet.profile_id)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_profile_summary={}",
        encode_value(&packet.compact_packet.profile_summary)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_provenance_note={}",
        encode_value(&packet.compact_packet.provenance_note)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_packet_digest={}",
        compact_packet_digest(&packet.compact_packet)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_device_area={}",
        format_real(packet.coefficients.vector_device_area.square_meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_scalar_transistor_area={}",
        format_real(packet.coefficients.scalar_transistor_area.square_meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_classifier_area={}",
        format_real(packet.coefficients.vector_classifier_area.square_meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_segment_area={}",
        format_real(packet.coefficients.route_segment_area.square_meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_local_route_length={}",
        format_real(packet.coefficients.local_route_length.meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_cross_route_length={}",
        format_real(packet.coefficients.cross_route_length.meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_segment_delay={}",
        format_real(packet.coefficients.route_segment_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_crossing_delay={}",
        format_real(packet.coefficients.route_crossing_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_buffer_delay={}",
        format_real(packet.coefficients.route_buffer_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_load_delay_coefficient={}",
        format_real(packet.coefficients.load_delay_coefficient.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_select_path_delay={}",
        format_real(packet.coefficients.select_path_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_segment_energy={}",
        format_real(packet.coefficients.route_segment_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_buffer_energy={}",
        format_real(packet.coefficients.route_buffer_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_classifier_delay={}",
        format_real(packet.coefficients.vector_classifier_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_scalar_classifier_delay={}",
        format_real(packet.coefficients.scalar_classifier_delay.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_classifier_energy={}",
        format_real(packet.coefficients.vector_classifier_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_scalar_classifier_energy={}",
        format_real(packet.coefficients.scalar_classifier_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_scalar_transistor_switch_energy={}",
        format_real(packet.coefficients.scalar_transistor_switch_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_classifier_leakage_power={}",
        format_real(packet.coefficients.vector_classifier_leakage_power.watts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_leakage_power={}",
        format_real(packet.coefficients.vector_leakage_power.watts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_scalar_leakage_power={}",
        format_real(packet.coefficients.scalar_leakage_power.watts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_leakage_power={}",
        format_real(packet.coefficients.route_leakage_power.watts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_output_vector_slew={}",
        format_real(packet.coefficients.output_vector_slew.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_output_scalar_slew={}",
        format_real(packet.coefficients.output_scalar_slew.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_internal_slew={}",
        format_real(packet.coefficients.internal_slew.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_vector_area_sharing_credit={}",
        format_real(packet.coefficients.vector_area_sharing_credit.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_packed_area_sharing_credit={}",
        format_real(packet.coefficients.packed_area_sharing_credit.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_factored_area_sharing_credit={}",
        format_real(packet.coefficients.factored_area_sharing_credit.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_coupling_disturbance={}",
        format_real(packet.coefficients.route_coupling_disturbance.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_route_coupling_delay_penalty={}",
        format_real(packet.coefficients.route_coupling_delay_penalty.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_drive_delay_sensitivity={}",
        format_real(packet.coefficients.drive_delay_sensitivity.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_drive_area_sensitivity={}",
        format_real(packet.coefficients.drive_area_sensitivity.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_output_load_limit={}",
        format_real(packet.coefficients.output_load_limit.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_select_input_capacitance={}",
        format_real(packet.coefficients.select_input_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "coef_select_path_energy={}",
        format_real(packet.coefficients.select_path_energy.joules())
    )
    .expect("writing to String cannot fail");
}

fn compact_packet_digest(packet: &SquaresistorParameterPacket) -> String {
    let mut digest = StableDigest::new();
    digest.update_str(&packet.profile_id);
    digest.update_str(&packet.profile_summary);
    digest.update_bool(packet.synthetic);
    digest.update_str(&packet.provenance_note);
    digest.update_f64(packet.ambient_temperature.kelvin());
    digest.update_f64(packet.body_bias.volts());
    update_compact_channel_digest(&mut digest, &packet.channel_x);
    update_compact_channel_digest(&mut digest, &packet.channel_y);
    digest.update_f64(packet.static_coupling.gate_x_from_y.value());
    digest.update_f64(packet.static_coupling.gate_y_from_x.value());
    digest.update_f64(packet.static_coupling.body_to_x.value());
    digest.update_f64(packet.static_coupling.body_to_y.value());
    digest.update_f64(packet.capacitive_coupling.c_xx.farads());
    digest.update_f64(packet.capacitive_coupling.c_xy.farads());
    digest.update_f64(packet.capacitive_coupling.c_yx.farads());
    digest.update_f64(packet.capacitive_coupling.c_yy.farads());
    digest.update_f64(packet.shared_source.resistance.ohms());
    digest.update_f64(packet.shared_source.capacitance.farads());
    digest.update_f64(packet.thermal_coupling.resistance.kelvin_per_watt());
    digest.update_f64(packet.loads.drain_x_supply.volts());
    digest.update_f64(packet.loads.drain_y_supply.volts());
    digest.update_f64(packet.loads.drain_x_load_capacitance.farads());
    digest.update_f64(packet.loads.drain_y_load_capacitance.farads());
    digest.update_f64(packet.voltage_levels.gate_x_low.volts());
    digest.update_f64(packet.voltage_levels.gate_x_high.volts());
    digest.update_f64(packet.voltage_levels.gate_y_low.volts());
    digest.update_f64(packet.voltage_levels.gate_y_high.volts());
    digest.update_f64(packet.thresholds.axis_x.amperes());
    digest.update_f64(packet.thresholds.axis_y.amperes());
    digest.update_f64(packet.timing.precharge.seconds());
    digest.update_f64(packet.timing.slew.seconds());
    digest.update_f64(packet.timing.skew.seconds());
    digest.update_f64(packet.timing.settle.seconds());
    digest.update_f64(packet.solver.operating_point_tolerance.value());
    digest.update_f64(packet.solver.current_tolerance.amperes());
    digest.update_u32(packet.solver.max_iterations);
    digest.update_f64(packet.solver.damping.value());
    digest.update_u32(packet.solver.series_iterations);
    digest.update_f64(packet.solver.derivative_delta.volts());
    digest.update_f64(packet.solver.time_step.seconds());
    digest.update_u64(
        u64::try_from(packet.solver.max_time_steps).expect("max_time_steps fits in u64"),
    );
    format!("fnv1a64:{:016x}", digest.finish())
}

fn update_compact_channel_digest(digest: &mut StableDigest, channel: &AlphaPowerChannelParameters) {
    digest.update_f64(channel.threshold_voltage.volts());
    digest.update_f64(channel.threshold_temperature_coefficient.volts_per_kelvin());
    digest.update_f64(channel.off_current.amperes());
    digest.update_f64(channel.subthreshold_slope_factor.value());
    digest.update_f64(channel.drive_coefficient.amperes_per_volt_alpha());
    digest.update_f64(channel.drive_temperature_exponent.value());
    digest.update_f64(channel.above_threshold_exponent.value());
    digest.update_f64(channel.channel_length_modulation.per_volt());
    digest.update_f64(channel.source_series_resistance.ohms());
    digest.update_f64(channel.drain_series_resistance.ohms());
    digest.update_f64(channel.input_capacitance.farads());
    digest.update_f64(channel.output_capacitance.farads());
    digest.update_f64(channel.miller_capacitance.farads());
    digest.update_f64(channel.nominal_temperature.kelvin());
}

struct StableDigest(u64);

impl StableDigest {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325_u64;
    const PRIME: u64 = 0x0100_0000_01b3;

    fn new() -> Self {
        Self(Self::OFFSET)
    }

    fn update_bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(Self::PRIME);
        }
    }

    fn update_bool(&mut self, value: bool) {
        self.update_bytes(&[u8::from(value)]);
    }

    fn update_u32(&mut self, value: u32) {
        self.update_bytes(&value.to_le_bytes());
    }

    fn update_u64(&mut self, value: u64) {
        self.update_bytes(&value.to_le_bytes());
    }

    fn update_str(&mut self, value: &str) {
        self.update_u64(u64::try_from(value.len()).expect("string length fits in u64"));
        self.update_bytes(value.as_bytes());
    }

    fn update_f64(&mut self, value: f64) {
        self.update_u64(value.to_bits());
    }

    fn finish(self) -> u64 {
        self.0
    }
}

fn write_operator_reference(output: &mut String, operator: &SquarebitNativeOperatorReference) {
    writeln!(output, "[operator={}]", operator.operator.label())
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "declared_output_kind={}",
        operator.declared_output_kind.label()
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "baseline_candidate={}",
        operator.baseline_candidate.label()
    )
    .expect("writing to String cannot fail");
    writeln!(output, "truth_table_count={}", operator.truth_table.len())
        .expect("writing to String cannot fail");
    for entry in &operator.truth_table {
        writeln!(
            output,
            "truth:{}=>{}",
            entry.input.label(),
            entry.output.label()
        )
        .expect("writing to String cannot fail");
    }
    writeln!(
        output,
        "transition_count={}",
        operator.input_transitions.len()
    )
    .expect("writing to String cannot fail");
    for transition in &operator.input_transitions {
        writeln!(
            output,
            "transition:{}=>{}|{}=>{}",
            transition.from.label(),
            transition.to.label(),
            transition.expected_output_from.label(),
            transition.expected_output_to.label()
        )
        .expect("writing to String cannot fail");
    }
    writeln!(
        output,
        "nominal_frontier={}",
        join_candidate_labels(&operator.nominal_pareto.frontier)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "nominal_dominated={}",
        join_candidate_labels(&operator.nominal_pareto.dominated)
    )
    .expect("writing to String cannot fail");
    for implementation in &operator.implementations {
        write_implementation(output, implementation);
    }
    for sweep in &operator.sweeps {
        write_sweep(output, sweep);
    }
}

fn write_implementation(output: &mut String, implementation: &NativeOperatorImplementationReport) {
    writeln!(output, "[candidate={}]", implementation.candidate.label())
        .expect("writing to String cannot fail");
    writeln!(output, "purpose={}", encode_value(&implementation.purpose))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_profile_id={}",
        encode_value(&implementation.compact_profile_id)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "compact_control={}",
        implementation.compact_control.label()
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "supports_declared_contract={}",
        implementation.supports_declared_contract
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "native_admission={}",
        match &implementation.native_admission {
            NativeAdmission::Admitted => "admitted".to_owned(),
            NativeAdmission::ControlBaseline => "control-baseline".to_owned(),
            NativeAdmission::Rejected { reason } => {
                format!("rejected:{}", encode_value(reason))
            }
        }
    )
    .expect("writing to String cannot fail");
    write_summary(output, &implementation.summary);
    write_ratios(output, &implementation.ratios);
    write_network(output, &implementation.network);
    for transition in &implementation.transitions {
        write_transition_report(output, transition);
    }
}

fn write_summary(output: &mut String, summary: &NativeOperatorSummary) {
    writeln!(output, "latency={}", format_real(summary.latency.seconds()))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "clock_period={}",
        format_real(summary.clock_period.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "throughput_vectors_per_cycle={}",
        format_real(summary.throughput_vectors_per_cycle.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "issue_interval_cycles={}",
        format_real(summary.issue_interval_cycles.value())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "area={}", format_real(summary.area.square_meters()))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "dynamic_energy={}",
        format_real(summary.dynamic_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "leakage_energy={}",
        format_real(summary.leakage_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "total_energy={}",
        format_real(summary.total_energy.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "simultaneous_switching_penalty={}",
        format_real(summary.simultaneous_switching_penalty.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "max_cross_disturbance={}",
        format_real(summary.max_cross_disturbance.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "temporary_invalid_transitions={}",
        summary.temporary_invalid_transitions
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "count_vector_devices={}",
        summary.counts.vector_devices
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "count_conventional_transistors={}",
        summary.counts.conventional_transistors
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "count_vector_classifiers={}",
        summary.counts.vector_classifiers
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "count_scalar_classifiers={}",
        summary.counts.scalar_classifiers
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "route_total_length={}",
        format_real(summary.route.total_length.meters())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "route_total_area={}",
        format_real(summary.route.total_area.square_meters())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "route_segments={}", summary.route.route_segments)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "route_cross_segments={}",
        summary.route.cross_route_segments
    )
    .expect("writing to String cannot fail");
    writeln!(output, "route_buffers={}", summary.route.route_buffers)
        .expect("writing to String cannot fail");
    writeln!(output, "route_crossings={}", summary.route.crossings)
        .expect("writing to String cannot fail");
    for pin in &summary.input_capacitance {
        writeln!(
            output,
            "input_capacitance:{}:{}={}",
            pin.pin,
            pin.signal_kind.label(),
            format_real(pin.capacitance.farads())
        )
        .expect("writing to String cannot fail");
    }
    writeln!(
        output,
        "output_load_x={}",
        option_capacitance(summary.output_load.x)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "output_load_y={}",
        option_capacitance(summary.output_load.y)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "output_load_scalar={}",
        option_capacitance(summary.output_load.scalar)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "output_load_limit={}",
        format_real(summary.output_load.limit.farads())
    )
    .expect("writing to String cannot fail");
}

fn write_ratios(output: &mut String, ratios: &NativeOperatorRatios) {
    writeln!(
        output,
        "ratio_baseline={}",
        ratios.baseline_candidate.label()
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "latency_ratio={}",
        format_real(ratios.latency_ratio.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "throughput_ratio={}",
        format_real(ratios.throughput_ratio.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "area_ratio={}",
        format_real(ratios.area_ratio.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "energy_ratio={}",
        format_real(ratios.energy_ratio.value())
    )
    .expect("writing to String cannot fail");
}

fn write_network(output: &mut String, network: &NativeCircuitNetwork) {
    writeln!(
        output,
        "network_external_scalar_boundary_nets={}",
        network.external_scalar_boundary_nets
    )
    .expect("writing to String cannot fail");
    for port in &network.ports {
        writeln!(
            output,
            "port:{}:{}:{}:{}",
            port.name,
            port.direction.label(),
            port.signal_kind.label(),
            port.net
        )
        .expect("writing to String cannot fail");
    }
    for net in &network.nets {
        writeln!(
            output,
            "net:{}:{}:{}:{}:{}",
            net.name,
            net.signal_kind.label(),
            net.boundary.label(),
            format_real(net.load_capacitance.farads()),
            option_capacitance(net.paired_load_capacitance)
        )
        .expect("writing to String cannot fail");
    }
    for instance in &network.instances {
        writeln!(
            output,
            "instance:{}:{}:{}:{}",
            instance.name,
            instance.kind.label(),
            instance.vector_devices,
            instance.conventional_transistors
        )
        .expect("writing to String cannot fail");
        for pin in &instance.pins {
            writeln!(
                output,
                "instance_pin:{}:{}:{}:{}:{}",
                instance.name,
                pin.name,
                pin.direction.label(),
                pin.signal_kind.label(),
                pin.net
            )
            .expect("writing to String cannot fail");
        }
    }
    for route in &network.routes {
        writeln!(
            output,
            "route:{}:{}:{}:{}:{}:{}:{}:{}",
            route.name,
            route.net,
            format_real(route.length.meters()),
            format_real(route.capacitance.farads()),
            format_real(route.delay.seconds()),
            route.crossings,
            route.buffers,
            route.shared_name.as_deref().unwrap_or("na")
        )
        .expect("writing to String cannot fail");
    }
    for classifier in &network.classifiers {
        writeln!(
            output,
            "classifier:{}:{}:{}:{}",
            classifier.name,
            classifier.kind.label(),
            classifier.input_net,
            classifier.output_net
        )
        .expect("writing to String cannot fail");
    }
    for shared in &network.shared_elements {
        writeln!(
            output,
            "shared:{}:{}:{}",
            shared.name,
            shared.kind.label(),
            shared.members.join(",")
        )
        .expect("writing to String cannot fail");
    }
}

fn write_transition_report(output: &mut String, transition: &NativeOperatorTransitionReport) {
    writeln!(
        output,
        "arc:{}:{}=>{}|observed:{}=>{}|x_delay={}|y_delay={}|output_delay={}|output_slew={}|internal_slew={}|dynamic_energy={}|leakage_energy={}|penalty={}|disturbance={}|temporary_invalid={}|compact_control={}|compact_transition={}|scenario={},{},{},{}|note={}",
        transition.transition_id,
        transition.input_from.label(),
        transition.input_to.label(),
        transition.observed_output_from.label(),
        transition.observed_output_to.label(),
        option_time(transition.x_delay),
        option_time(transition.y_delay),
        option_time(transition.output_delay),
        option_time(transition.critical_output_slew),
        format_real(transition.internal_slew.seconds()),
        format_real(transition.dynamic_energy.joules()),
        format_real(transition.leakage_energy.joules()),
        format_real(transition.simultaneous_switching_penalty.value()),
        format_real(transition.cross_disturbance.value()),
        transition.temporary_invalid_vector,
        transition.compact_trace.compact_control.label(),
        transition
            .compact_trace
            .source_transition
            .map_or_else(|| "na".to_owned(), |current| current.label().to_owned()),
        format_real(transition.compact_trace.scenario_coupling_scale.value()),
        format_real(transition.compact_trace.scenario_load_scale.value()),
        format_real(transition.compact_trace.scenario_route_scale.value()),
        format_real(transition.compact_trace.scenario_drive_scale.value()),
        encode_value(&transition.compact_trace.note)
    )
    .expect("writing to String cannot fail");
}

fn write_sweep(output: &mut String, sweep: &NativeSweepAnalysis) {
    writeln!(output, "[sweep={}]", sweep.dimension.label()).expect("writing to String cannot fail");
    for point in &sweep.points {
        writeln!(
            output,
            "sweep_point:{}:frontier={}",
            format_real(point.factor.value()),
            join_candidate_labels(&point.frontier)
        )
        .expect("writing to String cannot fail");
        for candidate in &point.candidates {
            writeln!(
                output,
                "sweep_candidate:{}:{}:{}:{}:{}:{}:{}:{}",
                format_real(point.factor.value()),
                candidate.candidate.label(),
                format_real(candidate.latency.seconds()),
                format_real(candidate.throughput_vectors_per_cycle.value()),
                format_real(candidate.area.square_meters()),
                format_real(candidate.total_energy.joules()),
                candidate.frontier_member,
                format_real(candidate.ratios.latency_ratio.value())
            )
            .expect("writing to String cannot fail");
            writeln!(
                output,
                "sweep_candidate_ratios:{}:{}:{}:{}:{}",
                candidate.candidate.label(),
                format_real(candidate.ratios.latency_ratio.value()),
                format_real(candidate.ratios.throughput_ratio.value()),
                format_real(candidate.ratios.area_ratio.value()),
                format_real(candidate.ratios.energy_ratio.value())
            )
            .expect("writing to String cannot fail");
        }
    }
    for summary in &sweep.break_even {
        writeln!(
            output,
            "break_even:{}:latency={}:throughput={}:area={}:energy={}:frontier={}",
            summary.candidate.label(),
            option_ratio(summary.latency_neutral_or_better),
            option_ratio(summary.throughput_neutral_or_better),
            option_ratio(summary.area_neutral_or_better),
            option_ratio(summary.energy_neutral_or_better),
            option_ratio(summary.frontier_entry)
        )
        .expect("writing to String cannot fail");
    }
}

fn build_scenario_model(
    packet: &SquarebitNativeOperatorPacket,
    factors: ScenarioFactors,
) -> NativeResult<ScenarioModel> {
    validate_positive_scale("coupling scale", factors.coupling)?;
    validate_positive_scale("load scale", factors.load)?;
    validate_positive_scale("route scale", factors.route)?;
    validate_positive_scale("drive scale", factors.drive)?;
    let compact_packet = scale_compact_packet(&packet.compact_packet, factors)?;
    let coupled = simulate_squaresistor_vector_sweep(
        &compact_packet,
        SquaresistorControlMode::CoupledVectorDevice,
    )?;
    let ideal = simulate_squaresistor_vector_sweep(
        &compact_packet,
        SquaresistorControlMode::IndependentPair,
    )?;
    let packed = simulate_squaresistor_vector_sweep(
        &compact_packet,
        SquaresistorControlMode::SharedInfrastructureNoCrossGate,
    )?;
    let separate = simulate_squaresistor_vector_sweep(
        &compact_packet,
        SquaresistorControlMode::MatchedSeparateTransistors,
    )?;
    let scalar = simulate_scalar_collapse_control(&compact_packet)?;
    Ok(ScenarioModel {
        factors,
        compact_packet,
        coupled,
        ideal,
        packed,
        separate,
        scalar,
    })
}

fn build_sweep_scenarios(
    packet: &SquarebitNativeOperatorPacket,
) -> NativeResult<Vec<(SweepDimension, Vec<ScenarioModel>)>> {
    let mut scenarios = Vec::new();
    for dimension in [
        SweepDimension::Coupling,
        SweepDimension::Load,
        SweepDimension::Route,
        SweepDimension::Drive,
    ] {
        let models = SWEEP_FACTORS
            .into_iter()
            .map(|factor| {
                let factors = match dimension {
                    SweepDimension::Coupling => ScenarioFactors {
                        coupling: factor,
                        load: 1.0,
                        route: 1.0,
                        drive: 1.0,
                    },
                    SweepDimension::Load => ScenarioFactors {
                        coupling: 1.0,
                        load: factor,
                        route: 1.0,
                        drive: 1.0,
                    },
                    SweepDimension::Route => ScenarioFactors {
                        coupling: 1.0,
                        load: 1.0,
                        route: factor,
                        drive: 1.0,
                    },
                    SweepDimension::Drive => ScenarioFactors {
                        coupling: 1.0,
                        load: 1.0,
                        route: 1.0,
                        drive: factor,
                    },
                };
                build_scenario_model(packet, factors)
            })
            .collect::<NativeResult<Vec<_>>>()?;
        scenarios.push((dimension, models));
    }
    Ok(scenarios)
}

fn build_operator_implementations(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    truth_table: &[NativeOperatorTruthTableEntry],
    input_transitions: &[NativeOperatorInputTransition],
    scenario: &ScenarioModel,
) -> NativeResult<Vec<NativeOperatorImplementationReport>> {
    let mut implementations = candidate_kinds(operator)
        .into_iter()
        .map(|candidate| {
            build_candidate_report(
                packet,
                operator,
                truth_table,
                input_transitions,
                scenario,
                candidate,
            )
        })
        .collect::<NativeResult<Vec<_>>>()?;
    let baseline_candidate = select_strongest_ordinary_candidate(&implementations)?;
    let baseline_summary = implementations
        .iter()
        .find(|implementation| implementation.candidate == baseline_candidate)
        .map(|implementation| implementation.summary.clone())
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidNetwork {
            operator: operator.label(),
            candidate: baseline_candidate.label(),
            reason: "selected ordinary baseline is missing from the implementation set".to_owned(),
        })?;
    for implementation in &mut implementations {
        implementation.ratios = compute_ratios(
            operator,
            implementation.candidate,
            baseline_candidate,
            &implementation.summary,
            &baseline_summary,
        )?;
    }
    Ok(implementations)
}

fn build_candidate_report(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    truth_table: &[NativeOperatorTruthTableEntry],
    input_transitions: &[NativeOperatorInputTransition],
    scenario: &ScenarioModel,
    candidate: OperatorImplementationKind,
) -> NativeResult<NativeOperatorImplementationReport> {
    let profile = operator_profile(operator);
    let blueprint = candidate_blueprint(operator, profile, candidate);
    let network = build_network(packet, operator, &blueprint);
    validate_network(operator, candidate, &network)?;
    let mut supports_declared_contract = blueprint.vector_device_instances == 0
        || scenario
            .sweep(blueprint.base_control)
            .dc
            .all_states_classify_correctly;
    for entry in truth_table {
        supports_declared_contract &=
            observed_output(operator, &blueprint, &network, scenario, entry.input)? == entry.output;
    }
    let native_admission = determine_native_admission(
        operator,
        candidate,
        &blueprint,
        &network,
        supports_declared_contract,
    );
    let transitions = input_transitions
        .iter()
        .map(|transition| {
            build_transition_report(packet, operator, transition, &blueprint, &network, scenario)
        })
        .collect::<NativeResult<Vec<_>>>()?;
    let summary = summarize_candidate(packet, operator, &blueprint, scenario, &transitions)?;
    let ratios = NativeOperatorRatios {
        baseline_candidate: candidate,
        latency_ratio: Ratio::try_from(1.0)?,
        throughput_ratio: Ratio::try_from(1.0)?,
        area_ratio: Ratio::try_from(1.0)?,
        energy_ratio: Ratio::try_from(1.0)?,
    };
    let report = NativeOperatorImplementationReport {
        candidate,
        purpose: candidate_purpose(candidate).to_owned(),
        compact_profile_id: scenario.compact_packet.profile_id.clone(),
        compact_control: blueprint.base_control,
        supports_declared_contract,
        native_admission,
        summary,
        ratios,
        transitions,
        network,
    };
    Ok(report)
}

fn build_operator_sweeps(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    sweep_scenarios: &[(SweepDimension, Vec<ScenarioModel>)],
) -> NativeResult<Vec<NativeSweepAnalysis>> {
    let truth_table = enumerate_squarebit_native_truth_table(operator)?;
    let input_transitions = enumerate_squarebit_native_input_transitions(operator)?;
    let mut sweeps = Vec::with_capacity(sweep_scenarios.len());
    for (dimension, scenarios) in sweep_scenarios {
        let mut points = Vec::with_capacity(scenarios.len());
        for scenario in scenarios {
            let implementations = build_operator_implementations(
                packet,
                operator,
                &truth_table,
                &input_transitions,
                scenario,
            )?;
            let frontier = classify_pareto(&implementations).frontier;
            let candidates = implementations
                .into_iter()
                .map(|implementation| NativeSweepCandidatePoint {
                    candidate: implementation.candidate,
                    latency: implementation.summary.latency,
                    throughput_vectors_per_cycle: implementation
                        .summary
                        .throughput_vectors_per_cycle,
                    area: implementation.summary.area,
                    total_energy: implementation.summary.total_energy,
                    frontier_member: frontier.contains(&implementation.candidate),
                    ratios: implementation.ratios,
                })
                .collect::<Vec<_>>();
            points.push(NativeSweepPoint {
                factor: Ratio::try_from(match dimension {
                    SweepDimension::Coupling => scenario.factors.coupling,
                    SweepDimension::Load => scenario.factors.load,
                    SweepDimension::Route => scenario.factors.route,
                    SweepDimension::Drive => scenario.factors.drive,
                })?,
                frontier,
                candidates,
            });
        }
        let break_even = build_break_even(*dimension, points.as_slice());
        sweeps.push(NativeSweepAnalysis {
            dimension: *dimension,
            points,
            break_even,
        });
    }
    Ok(sweeps)
}

fn build_break_even(
    dimension: SweepDimension,
    points: &[NativeSweepPoint],
) -> Vec<NativeBreakEvenSummary> {
    let mut candidates = BTreeSet::new();
    for point in points {
        for candidate in &point.candidates {
            candidates.insert(candidate.candidate);
        }
    }

    candidates
        .into_iter()
        .map(|candidate| NativeBreakEvenSummary {
            candidate,
            latency_neutral_or_better: boundary_factor(dimension, points, candidate, |current| {
                current.ratios.latency_ratio.value() >= 1.0
            }),
            throughput_neutral_or_better: boundary_factor(
                dimension,
                points,
                candidate,
                |current| current.ratios.throughput_ratio.value() >= 1.0,
            ),
            area_neutral_or_better: boundary_factor(dimension, points, candidate, |current| {
                current.ratios.area_ratio.value() <= 1.0
            }),
            energy_neutral_or_better: boundary_factor(dimension, points, candidate, |current| {
                current.ratios.energy_ratio.value() <= 1.0
            }),
            frontier_entry: boundary_factor(dimension, points, candidate, |current| {
                current.frontier_member
            }),
        })
        .collect()
}

fn boundary_factor(
    dimension: SweepDimension,
    points: &[NativeSweepPoint],
    candidate: OperatorImplementationKind,
    predicate: impl Fn(&NativeSweepCandidatePoint) -> bool,
) -> Option<Ratio> {
    let mut matches = points.iter().filter_map(|point| {
        point
            .candidates
            .iter()
            .find(|current| current.candidate == candidate && predicate(current))
            .map(|_| point.factor)
    });
    match dimension {
        SweepDimension::Drive => matches.next(),
        SweepDimension::Coupling | SweepDimension::Load | SweepDimension::Route => {
            matches.next_back()
        }
    }
}

fn select_strongest_ordinary_candidate(
    implementations: &[NativeOperatorImplementationReport],
) -> NativeResult<OperatorImplementationKind> {
    implementations
        .iter()
        .filter(|implementation| is_ordinary_candidate(implementation.candidate))
        .min_by(|left, right| compare_ordinary_strength(&left.summary, &right.summary))
        .map(|implementation| implementation.candidate)
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidNetwork {
            operator: "ordinary-baseline",
            candidate: "ordinary-baseline",
            reason: "no ordinary control candidates were emitted".to_owned(),
        })
}

fn is_ordinary_candidate(candidate: OperatorImplementationKind) -> bool {
    matches!(
        candidate,
        OperatorImplementationKind::ConventionalSeparateLanes
            | OperatorImplementationKind::ConventionalPacked
            | OperatorImplementationKind::ConventionalFactored
    )
}

fn compare_ordinary_strength(
    left: &NativeOperatorSummary,
    right: &NativeOperatorSummary,
) -> std::cmp::Ordering {
    right
        .throughput_vectors_per_cycle
        .value()
        .total_cmp(&left.throughput_vectors_per_cycle.value())
        .then_with(|| left.latency.seconds().total_cmp(&right.latency.seconds()))
        .then_with(|| {
            left.area
                .square_meters()
                .total_cmp(&right.area.square_meters())
        })
        .then_with(|| {
            left.total_energy
                .joules()
                .total_cmp(&right.total_energy.joules())
        })
}

fn classify_pareto(implementations: &[NativeOperatorImplementationReport]) -> ParetoClassification {
    let compared = implementations
        .iter()
        .filter(|implementation| implementation.supports_declared_contract)
        .collect::<Vec<_>>();
    let frontier = compared
        .iter()
        .filter_map(|candidate| {
            let dominated = compared.iter().any(|other| {
                other.candidate != candidate.candidate
                    && dominates(&other.summary, &candidate.summary)
            });
            (!dominated).then_some(candidate.candidate)
        })
        .collect::<Vec<_>>();
    let dominated = compared
        .iter()
        .filter_map(|candidate| {
            (!frontier.contains(&candidate.candidate)).then_some(candidate.candidate)
        })
        .collect::<Vec<_>>();
    ParetoClassification {
        frontier,
        dominated,
    }
}

fn dominates(left: &NativeOperatorSummary, right: &NativeOperatorSummary) -> bool {
    let no_worse = left.latency.seconds() <= right.latency.seconds()
        && left.area.square_meters() <= right.area.square_meters()
        && left.total_energy.joules() <= right.total_energy.joules()
        && left.throughput_vectors_per_cycle.value() >= right.throughput_vectors_per_cycle.value();
    let strictly_better = left.latency.seconds() < right.latency.seconds()
        || left.area.square_meters() < right.area.square_meters()
        || left.total_energy.joules() < right.total_energy.joules()
        || left.throughput_vectors_per_cycle.value() > right.throughput_vectors_per_cycle.value();
    no_worse && strictly_better
}

fn compute_ratios(
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    baseline_candidate: OperatorImplementationKind,
    summary: &NativeOperatorSummary,
    baseline: &NativeOperatorSummary,
) -> NativeResult<NativeOperatorRatios> {
    Ok(NativeOperatorRatios {
        baseline_candidate,
        latency_ratio: ratio_division(
            operator,
            candidate,
            "latency",
            baseline.latency.seconds(),
            summary.latency.seconds(),
        )?,
        throughput_ratio: ratio_division(
            operator,
            candidate,
            "throughput",
            summary.throughput_vectors_per_cycle.value(),
            baseline.throughput_vectors_per_cycle.value(),
        )?,
        area_ratio: ratio_division(
            operator,
            candidate,
            "area",
            summary.area.square_meters(),
            baseline.area.square_meters(),
        )?,
        energy_ratio: ratio_division(
            operator,
            candidate,
            "energy",
            summary.total_energy.joules(),
            baseline.total_energy.joules(),
        )?,
    })
}

fn ratio_division(
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    metric: &'static str,
    numerator: f64,
    denominator: f64,
) -> NativeResult<Ratio> {
    if !denominator.is_finite() || denominator == 0.0 {
        return Err(SquarebitNativeOperatorError::InvalidRatioDenominator {
            operator: operator.label(),
            candidate: candidate.label(),
            metric,
            value: denominator,
        });
    }
    Ratio::try_from(numerator / denominator).map_err(Into::into)
}

fn summarize_candidate(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    transitions: &[NativeOperatorTransitionReport],
) -> NativeResult<NativeOperatorSummary> {
    let latency = max_reported_time(
        transitions
            .iter()
            .filter_map(|transition| transition.output_delay),
        operator,
        blueprint.kind,
        "latency",
    )?;
    let throughput_vectors_per_cycle =
        Ratio::try_from(1.0 / f64::from(blueprint.issue_interval_cycles))?;
    let issue_interval_cycles = Ratio::try_from(f64::from(blueprint.issue_interval_cycles))?;
    let route = summarize_route(packet, blueprint, scenario)?;
    let counts = summarize_counts(blueprint);
    let input_capacitance = summarize_input_capacitance(packet, operator, blueprint)?;
    let output_load = summarize_output_load(packet, operator, scenario, blueprint)?;
    let dynamic_energy = Energy::try_from(
        transitions
            .iter()
            .map(|transition| transition.dynamic_energy.joules())
            .fold(0.0_f64, f64::max),
    )?;
    let leakage_energy = Energy::try_from(
        transitions
            .iter()
            .map(|transition| transition.leakage_energy.joules())
            .fold(0.0_f64, f64::max),
    )?;
    let total_energy = Energy::try_from(dynamic_energy.joules() + leakage_energy.joules())?;
    let simultaneous_switching_penalty = Ratio::try_from(
        transitions
            .iter()
            .map(|transition| transition.simultaneous_switching_penalty.value())
            .fold(1.0_f64, f64::max),
    )?;
    let max_cross_disturbance = Ratio::try_from(
        transitions
            .iter()
            .map(|transition| transition.cross_disturbance.value())
            .fold(0.0_f64, f64::max),
    )?;
    let temporary_invalid_transitions = transitions
        .iter()
        .filter(|transition| transition.temporary_invalid_vector)
        .count();
    let area = summarize_area(packet, blueprint, &counts, &route, scenario)?;
    Ok(NativeOperatorSummary {
        latency,
        clock_period: latency,
        throughput_vectors_per_cycle,
        issue_interval_cycles,
        area,
        dynamic_energy,
        leakage_energy,
        total_energy,
        input_capacitance,
        output_load,
        route,
        counts,
        simultaneous_switching_penalty,
        max_cross_disturbance,
        temporary_invalid_transitions,
    })
}

fn summarize_area(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    counts: &ImplementationCounts,
    route: &RouteEstimate,
    scenario: &ScenarioModel,
) -> NativeResult<Area> {
    let drive_area_factor = scenario
        .factors
        .drive
        .powf(packet.coefficients.drive_area_sensitivity.value().max(0.0));
    let vector_area = packet.coefficients.vector_device_area.square_meters()
        * f64::from(counts.vector_devices)
        * drive_area_factor;
    let shared_logic_area = packet.coefficients.scalar_transistor_area.square_meters()
        * f64::from(blueprint.logic_transistors)
        * drive_area_factor;
    let support_transistor_area = packet.coefficients.scalar_transistor_area.square_meters()
        * f64::from(
            counts
                .conventional_transistors
                .saturating_sub(blueprint.logic_transistors),
        )
        * drive_area_factor;
    let vector_classifier_area = packet.coefficients.vector_classifier_area.square_meters()
        * f64::from(counts.vector_classifiers);
    let creditable_area = vector_area + shared_logic_area;
    let credit = match blueprint.sharing_credit {
        SharingCredit::None => 0.0,
        SharingCredit::Vector => packet.coefficients.vector_area_sharing_credit.value(),
        SharingCredit::Packed => packet.coefficients.packed_area_sharing_credit.value(),
        SharingCredit::Factored => packet.coefficients.factored_area_sharing_credit.value(),
    };
    Area::try_from(
        creditable_area * (1.0 - credit)
            + support_transistor_area
            + vector_classifier_area
            + route.total_area.square_meters(),
    )
}

fn summarize_route(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
) -> NativeResult<RouteEstimate> {
    let route_scale = scenario.factors.route;
    let local_routes = blueprint
        .route_segments
        .saturating_sub(blueprint.cross_route_segments);
    let total_length = Length::try_from(
        (packet.coefficients.local_route_length.meters() * f64::from(local_routes)
            + packet.coefficients.cross_route_length.meters()
                * f64::from(blueprint.cross_route_segments))
            * route_scale,
    )?;
    let total_area = Area::try_from(
        packet.coefficients.route_segment_area.square_meters()
            * f64::from(blueprint.route_segments)
            * route_scale,
    )?;
    Ok(RouteEstimate {
        total_length,
        total_area,
        route_segments: blueprint.route_segments,
        cross_route_segments: blueprint.cross_route_segments,
        route_buffers: blueprint.route_buffers,
        crossings: blueprint.cross_route_segments,
    })
}

fn summarize_counts(blueprint: &CandidateBlueprint) -> ImplementationCounts {
    let support_transistors = blueprint.boundary_unpack_instances * 4
        + blueprint.boundary_pack_instances * 4
        + blueprint.route_buffers * 4
        + blueprint.scalar_classifier_count * 4;
    ImplementationCounts {
        vector_devices: blueprint.vector_device_instances,
        conventional_transistors: blueprint.logic_transistors + support_transistors,
        vector_classifiers: blueprint.vector_classifier_count,
        scalar_classifiers: blueprint.scalar_classifier_count,
    }
}

fn summarize_input_capacitance(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
) -> NativeResult<Vec<PinCapacitance>> {
    let mut input_capacitance = Vec::new();
    match operator_profile(operator).family {
        OperatorFamily::Unary => {
            input_capacitance.push(PinCapacitance {
                pin: "a".to_owned(),
                signal_kind: SignalKind::Vector,
                capacitance: vector_input_capacitance(packet, blueprint.base_control)?,
            });
        }
        OperatorFamily::Binary | OperatorFamily::Compare => {
            for pin in ["a", "b"] {
                input_capacitance.push(PinCapacitance {
                    pin: pin.to_owned(),
                    signal_kind: SignalKind::Vector,
                    capacitance: vector_input_capacitance(packet, blueprint.base_control)?,
                });
            }
        }
        OperatorFamily::Mux => {
            for pin in ["d0", "d1"] {
                input_capacitance.push(PinCapacitance {
                    pin: pin.to_owned(),
                    signal_kind: SignalKind::Vector,
                    capacitance: vector_input_capacitance(packet, blueprint.base_control)?,
                });
            }
            input_capacitance.push(PinCapacitance {
                pin: "sel".to_owned(),
                signal_kind: SignalKind::Scalar,
                capacitance: packet.coefficients.select_input_capacitance,
            });
        }
    }
    Ok(input_capacitance)
}

fn summarize_output_load(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    scenario: &ScenarioModel,
    blueprint: &CandidateBlueprint,
) -> NativeResult<OutputLoadProfile> {
    let limit = Capacitance::try_from(
        packet.coefficients.output_load_limit.farads() * scenario.factors.drive
            / scenario.factors.route,
    )?;
    if operator.declared_output_kind() == SignalKind::Vector
        && blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract
    {
        Ok(OutputLoadProfile {
            x: Some(scenario.compact_packet.loads.drain_x_load_capacitance),
            y: Some(scenario.compact_packet.loads.drain_y_load_capacitance),
            scalar: None,
            limit,
        })
    } else {
        let scalar =
            Capacitance::try_from(scalar_output_load_capacitance_f64(scenario, blueprint))?;
        Ok(OutputLoadProfile {
            x: None,
            y: None,
            scalar: Some(scalar),
            limit,
        })
    }
}

fn scalar_output_load_capacitance_f64(
    scenario: &ScenarioModel,
    blueprint: &CandidateBlueprint,
) -> f64 {
    if blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse {
        scenario
            .compact_packet
            .loads
            .drain_x_load_capacitance
            .farads()
    } else {
        f64::midpoint(
            scenario
                .compact_packet
                .loads
                .drain_x_load_capacitance
                .farads(),
            scenario
                .compact_packet
                .loads
                .drain_y_load_capacitance
                .farads(),
        )
    }
}

fn scalar_output_supply_voltage_f64(
    scenario: &ScenarioModel,
    blueprint: &CandidateBlueprint,
) -> f64 {
    if blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse {
        scenario.compact_packet.loads.drain_x_supply.volts()
    } else {
        f64::midpoint(
            scenario.compact_packet.loads.drain_x_supply.volts(),
            scenario.compact_packet.loads.drain_y_supply.volts(),
        )
    }
}

fn output_axis_load_capacitance_f64(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    axis_x: bool,
) -> f64 {
    if operator.declared_output_kind() == SignalKind::Vector
        && blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract
    {
        if axis_x {
            scenario
                .compact_packet
                .loads
                .drain_x_load_capacitance
                .farads()
        } else {
            scenario
                .compact_packet
                .loads
                .drain_y_load_capacitance
                .farads()
        }
    } else {
        scalar_output_load_capacitance_f64(scenario, blueprint)
    }
}

fn output_axis_supply_voltage_f64(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    axis_x: bool,
) -> f64 {
    if operator.declared_output_kind() == SignalKind::Vector
        && blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract
    {
        if axis_x {
            scenario.compact_packet.loads.drain_x_supply.volts()
        } else {
            scenario.compact_packet.loads.drain_y_supply.volts()
        }
    } else {
        scalar_output_supply_voltage_f64(scenario, blueprint)
    }
}

fn output_load_delay_seconds(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    axis_x: bool,
) -> f64 {
    let normalized_load = output_axis_load_capacitance_f64(operator, blueprint, scenario, axis_x)
        / packet.coefficients.output_load_limit.farads();
    packet.coefficients.load_delay_coefficient.seconds()
        * normalized_load
        * scenario
            .factors
            .drive
            .powf(-packet.coefficients.drive_delay_sensitivity.value().max(0.0))
}

fn ordinary_output_load_energy_joules(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    output_axis_changes: (bool, bool),
    observed_output_changes: bool,
) -> f64 {
    let axis_energy = |axis_x: bool| {
        let load = output_axis_load_capacitance_f64(operator, blueprint, scenario, axis_x);
        let supply = output_axis_supply_voltage_f64(operator, blueprint, scenario, axis_x);
        0.5 * load * supply * supply
    };
    match operator.declared_output_kind() {
        SignalKind::Vector
            if blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract =>
        {
            f64::from(output_axis_changes.0) * axis_energy(true)
                + f64::from(output_axis_changes.1) * axis_energy(false)
        }
        _ if observed_output_changes => axis_energy(true),
        _ => 0.0,
    }
}

fn mux_select_changes(transition: &NativeOperatorInputTransition) -> bool {
    matches!(
        (transition.from, transition.to),
        (
            NativeOperatorInput::Mux { select: from_select, .. },
            NativeOperatorInput::Mux { select: to_select, .. },
        ) if from_select != to_select
    )
}

fn mux_select_delay_seconds(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    scenario: &ScenarioModel,
    transition: &NativeOperatorInputTransition,
) -> f64 {
    if operator == SquarebitNativeOperator::MuxXy && mux_select_changes(transition) {
        packet.coefficients.select_path_delay.seconds()
            * scenario
                .factors
                .drive
                .powf(-packet.coefficients.drive_delay_sensitivity.value().max(0.0))
    } else {
        0.0
    }
}

fn expected_output_axis_changes(transition: &NativeOperatorInputTransition) -> (bool, bool) {
    match (
        transition.expected_output_from,
        transition.expected_output_to,
    ) {
        (NativeOperatorOutput::Vector(from), NativeOperatorOutput::Vector(to)) => {
            let (from_x, from_y) = from.bits();
            let (to_x, to_y) = to.bits();
            (from_x != to_x, from_y != to_y)
        }
        _ => (true, true),
    }
}

fn build_transition_report(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    transition: &NativeOperatorInputTransition,
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    scenario: &ScenarioModel,
) -> NativeResult<NativeOperatorTransitionReport> {
    let observed_output_from =
        observed_output(operator, blueprint, network, scenario, transition.from)?;
    let observed_output_to =
        observed_output(operator, blueprint, network, scenario, transition.to)?;
    let observed_output_changes = observed_output_from != observed_output_to;
    let sweep = scenario.sweep(blueprint.base_control);
    let axis_sources = trace_axis_sources(operator, transition)?;
    let source_transition = select_dominant_source_transition(sweep, operator, &axis_sources)?;
    let base_transition = lookup_transition(sweep, source_transition)?;
    let route_delay_seconds = route_delay_seconds(packet, blueprint, scenario);
    let classifier_delay_seconds = classifier_delay_seconds(packet, blueprint, operator);
    let logic_multiplier = f64::from(blueprint.logic_depth.max(1))
        * scenario
            .factors
            .drive
            .powf(-packet.coefficients.drive_delay_sensitivity.value().max(0.0));
    let x_load_delay_seconds =
        output_load_delay_seconds(packet, operator, blueprint, scenario, true);
    let y_load_delay_seconds =
        output_load_delay_seconds(packet, operator, blueprint, scenario, false);
    let select_delay_seconds = mux_select_delay_seconds(packet, operator, scenario, transition);
    let (expected_x_changes, expected_y_changes) = expected_output_axis_changes(transition);
    let x_delay = expected_x_changes
        .then(|| mapped_axis_delay(sweep, operator, &axis_sources.x, "x"))
        .transpose()?
        .flatten()
        .map(|delay| {
            Time::try_from(
                delay.seconds() * logic_multiplier
                    + route_delay_seconds
                    + classifier_delay_seconds
                    + x_load_delay_seconds
                    + select_delay_seconds,
            )
        })
        .transpose()?;
    let y_delay = expected_y_changes
        .then(|| mapped_axis_delay(sweep, operator, &axis_sources.y, "y"))
        .transpose()?
        .flatten()
        .map(|delay| {
            Time::try_from(
                delay.seconds() * logic_multiplier
                    + route_delay_seconds
                    + classifier_delay_seconds
                    + y_load_delay_seconds
                    + select_delay_seconds,
            )
        })
        .transpose()?;
    let output_delay = if observed_output_changes {
        match observed_output_to {
            NativeOperatorOutput::Vector(_) | NativeOperatorOutput::Scalar(_) => x_delay
                .into_iter()
                .chain(y_delay)
                .max_by(|left, right| left.seconds().total_cmp(&right.seconds())),
        }
    } else {
        None
    };
    let base_output_slew = match observed_output_to {
        NativeOperatorOutput::Vector(_) => packet.coefficients.output_vector_slew,
        NativeOperatorOutput::Scalar(_) => packet.coefficients.output_scalar_slew,
    };
    let critical_output_slew = observed_output_changes
        .then(|| {
            Time::try_from(
                base_output_slew.seconds() * logic_multiplier
                    + route_delay_seconds * 0.5
                    + classifier_delay_seconds * 0.25
                    + x_load_delay_seconds.max(y_load_delay_seconds) * 0.5
                    + select_delay_seconds * 0.5,
            )
        })
        .transpose()?;
    let internal_slew =
        Time::try_from(packet.coefficients.internal_slew.seconds() * logic_multiplier)?;
    let dynamic_energy = dynamic_energy(
        packet,
        operator,
        blueprint,
        scenario,
        base_transition,
        (expected_x_changes, expected_y_changes),
        observed_output_changes,
        mux_select_changes(transition),
    )?;
    let latency_for_leakage = output_delay.unwrap_or(internal_slew);
    let leakage_energy = leakage_energy(packet, blueprint, scenario, latency_for_leakage)?;
    let simultaneous_switching_penalty = simultaneous_penalty(
        packet,
        operator,
        blueprint,
        scenario,
        source_transition,
        output_delay,
    )?;
    let cross_disturbance = cross_disturbance(packet, blueprint, scenario, sweep, base_transition)?;
    let temporary_invalid_vector =
        base_transition.temporary_misclassification || cross_disturbance.value() >= 0.25;
    Ok(NativeOperatorTransitionReport {
        transition_id: format!("{}=>{}", transition.from.label(), transition.to.label()),
        input_from: transition.from,
        input_to: transition.to,
        expected_output_from: transition.expected_output_from,
        expected_output_to: transition.expected_output_to,
        observed_output_from,
        observed_output_to,
        observed_output_changes,
        x_delay,
        y_delay,
        output_delay,
        critical_output_slew,
        internal_slew,
        dynamic_energy,
        leakage_energy,
        simultaneous_switching_penalty,
        cross_disturbance,
        temporary_invalid_vector,
        compact_trace: NativeCompactArcTrace {
            compact_profile_id: scenario.compact_packet.profile_id.clone(),
            compact_control: blueprint.base_control,
            source_transition: Some(source_transition),
            scenario_coupling_scale: Ratio::try_from(scenario.factors.coupling)?,
            scenario_load_scale: Ratio::try_from(scenario.factors.load)?,
            scenario_route_scale: Ratio::try_from(scenario.factors.route)?,
            scenario_drive_scale: Ratio::try_from(scenario.factors.drive)?,
            note: compact_trace_note(operator, blueprint, transition),
        },
    })
}

fn compact_trace_note(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    transition: &NativeOperatorInputTransition,
) -> String {
    match blueprint.observed_output_mode {
        ObservedOutputMode::DeclaredContract => {
            if operator == SquarebitNativeOperator::MuxXy && mux_select_changes(transition) {
                format!(
                    "{} timing arc traced through {} plus synthetic select-path coefficient",
                    operator.label(),
                    blueprint.base_control.label()
                )
            } else {
                format!(
                    "{} timing arc traced through {}",
                    operator.label(),
                    blueprint.base_control.label()
                )
            }
        }
        ObservedOutputMode::ScalarCollapse => build_transition_note(
            blueprint.base_control,
            SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S11)
                .expect("constant is nonidentity"),
        ),
    }
}

fn dynamic_energy(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    base_transition: &crate::TransitionResult,
    output_axis_changes: (bool, bool),
    observed_output_changes: bool,
    select_changes: bool,
) -> NativeResult<Energy> {
    let vector_logic = if blueprint.vector_device_instances > 0 {
        base_transition.terminal_energy.total()?.joules()
            * f64::from(blueprint.vector_device_instances)
    } else {
        0.0
    };
    let ordinary_logic = packet.coefficients.scalar_transistor_switch_energy.joules()
        * f64::from(
            blueprint.logic_transistors
                + blueprint.boundary_unpack_instances * 4
                + blueprint.boundary_pack_instances * 4,
        )
        * scenario.factors.drive;
    let ordinary_load = if blueprint.vector_device_instances == 0 {
        ordinary_output_load_energy_joules(
            operator,
            blueprint,
            scenario,
            output_axis_changes,
            observed_output_changes,
        )
    } else {
        0.0
    };
    let select_energy = if operator == SquarebitNativeOperator::MuxXy && select_changes {
        packet.coefficients.select_path_energy.joules()
    } else {
        0.0
    };
    let route = packet.coefficients.route_segment_energy.joules()
        * f64::from(blueprint.route_segments)
        * scenario.factors.route
        + packet.coefficients.route_buffer_energy.joules() * f64::from(blueprint.route_buffers);
    let classifiers = packet.coefficients.vector_classifier_energy.joules()
        * f64::from(blueprint.vector_classifier_count)
        + packet.coefficients.scalar_classifier_energy.joules()
            * f64::from(blueprint.scalar_classifier_count);
    let extra = if blueprint.clock_regression {
        1.10
    } else {
        1.0
    };
    Energy::try_from(
        (vector_logic + ordinary_logic + ordinary_load + route + classifiers + select_energy)
            * extra,
    )
    .map_err(Into::into)
}

fn leakage_energy(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    _scenario: &ScenarioModel,
    latency: Time,
) -> NativeResult<Energy> {
    let support_transistors = blueprint.logic_transistors
        + blueprint.boundary_unpack_instances * 4
        + blueprint.boundary_pack_instances * 4
        + blueprint.route_buffers * 4
        + blueprint.scalar_classifier_count * 4;
    let leakage_power = packet.coefficients.vector_leakage_power.watts()
        * f64::from(blueprint.vector_device_instances)
        + packet.coefficients.vector_classifier_leakage_power.watts()
            * f64::from(blueprint.vector_classifier_count)
        + packet.coefficients.scalar_leakage_power.watts() * f64::from(support_transistors)
        + packet.coefficients.route_leakage_power.watts() * f64::from(blueprint.route_segments);
    Energy::try_from(leakage_power * latency.seconds()).map_err(Into::into)
}

fn simultaneous_penalty(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    source_transition: SquaresistorTransition,
    output_delay: Option<Time>,
) -> NativeResult<Ratio> {
    if !source_transition.x_changes() || !source_transition.y_changes() {
        return Ratio::try_from(1.0).map_err(Into::into);
    }
    let sweep = scenario.sweep(blueprint.base_control);
    let single_x = lookup_transition(
        sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10)?,
    )?
    .delay_x
    .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
        operator: operator.label(),
        reason: "single-axis x reference delay is missing".to_owned(),
    })?;
    let single_y = lookup_transition(
        sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S01)?,
    )?
    .delay_y
    .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
        operator: operator.label(),
        reason: "single-axis y reference delay is missing".to_owned(),
    })?;
    let logic_multiplier = f64::from(blueprint.logic_depth.max(1))
        * scenario
            .factors
            .drive
            .powf(-packet.coefficients.drive_delay_sensitivity.value().max(0.0));
    let candidate_overhead = route_delay_seconds(packet, blueprint, scenario)
        + classifier_delay_seconds(packet, blueprint, operator);
    let reference = (single_x.seconds() * logic_multiplier
        + candidate_overhead
        + output_load_delay_seconds(packet, operator, blueprint, scenario, true))
    .max(
        single_y.seconds() * logic_multiplier
            + candidate_overhead
            + output_load_delay_seconds(packet, operator, blueprint, scenario, false),
    );
    let Some(measured) = output_delay else {
        return Ratio::try_from(1.0).map_err(Into::into);
    };
    Ratio::try_from(measured.seconds() / reference).map_err(Into::into)
}

fn cross_disturbance(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    sweep: &SquaresistorVectorSweep,
    base_transition: &crate::TransitionResult,
) -> NativeResult<Ratio> {
    let base = [
        base_transition
            .unchanged_axis_disturbance_x
            .map(|current| current.amperes() / sweep.dc.thresholds.axis_x.amperes()),
        base_transition
            .unchanged_axis_disturbance_y
            .map(|current| current.amperes() / sweep.dc.thresholds.axis_y.amperes()),
    ]
    .into_iter()
    .flatten()
    .fold(0.0_f64, f64::max);
    let route_extra = if blueprint.route_coupling_only
        || (blueprint.cross_route_segments > 0
            && blueprint.kind != OperatorImplementationKind::IdealZeroCouplingVector)
    {
        packet.coefficients.route_coupling_disturbance.value()
            * scenario.factors.route
            * f64::from(blueprint.cross_route_segments.max(1))
    } else {
        0.0
    };
    Ratio::try_from(base + route_extra).map_err(Into::into)
}

fn route_delay_seconds(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
) -> f64 {
    let base = packet.coefficients.route_segment_delay.seconds()
        * f64::from(blueprint.route_segments)
        * scenario.factors.route
        + packet.coefficients.route_crossing_delay.seconds()
            * f64::from(blueprint.cross_route_segments)
            * scenario.factors.route
        + packet.coefficients.route_buffer_delay.seconds() * f64::from(blueprint.route_buffers);
    let route_penalty = if blueprint.route_coupling_only {
        1.0 + packet.coefficients.route_coupling_delay_penalty.value() * scenario.factors.route
    } else {
        1.0
    };
    let regression_penalty = if blueprint.clock_regression {
        1.15
    } else {
        1.0
    };
    base * route_penalty * regression_penalty
}

fn classifier_delay_seconds(
    packet: &SquarebitNativeOperatorPacket,
    blueprint: &CandidateBlueprint,
    operator: SquarebitNativeOperator,
) -> f64 {
    let vector_delay = packet.coefficients.vector_classifier_delay.seconds()
        * f64::from(blueprint.vector_classifier_count);
    let scalar_delay = if blueprint.scalar_classifier_count == 0 {
        0.0
    } else if operator.declared_output_kind() == SignalKind::Vector {
        packet.coefficients.scalar_classifier_delay.seconds()
    } else {
        packet.coefficients.scalar_classifier_delay.seconds()
            * f64::from(blueprint.scalar_classifier_count)
    };
    match operator.declared_output_kind() {
        SignalKind::Vector => vector_delay.max(scalar_delay),
        SignalKind::Scalar => vector_delay + scalar_delay,
    }
}

fn vector_input_capacitance(
    packet: &SquarebitNativeOperatorPacket,
    control: SquaresistorControlMode,
) -> NativeResult<Capacitance> {
    let direct = packet.compact_packet.channel_x.input_capacitance.farads()
        + packet.compact_packet.channel_y.input_capacitance.farads();
    let self_caps = packet.compact_packet.capacitive_coupling.c_xx.farads()
        + packet.compact_packet.capacitive_coupling.c_yy.farads();
    let cross_caps = match control {
        SquaresistorControlMode::CoupledVectorDevice => {
            packet.compact_packet.capacitive_coupling.c_xy.farads()
                + packet.compact_packet.capacitive_coupling.c_yx.farads()
        }
        SquaresistorControlMode::SharedInfrastructureNoCrossGate => 0.0,
        SquaresistorControlMode::IndependentPair
        | SquaresistorControlMode::MatchedSeparateTransistors => 0.0,
    };
    Capacitance::try_from(direct + self_caps + cross_caps).map_err(Into::into)
}

fn scalar_net_load(load_capacitance: Capacitance) -> (Capacitance, Option<Capacitance>) {
    (load_capacitance, None)
}

fn vector_net_loads(packet: &SquarebitNativeOperatorPacket) -> (Capacitance, Option<Capacitance>) {
    (
        packet.compact_packet.loads.drain_x_load_capacitance,
        Some(packet.compact_packet.loads.drain_y_load_capacitance),
    )
}

fn scalar_output_net_load(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
) -> Capacitance {
    if operator.declared_output_kind() == SignalKind::Scalar
        && blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract
    {
        Capacitance::try_from(f64::midpoint(
            packet
                .compact_packet
                .loads
                .drain_x_load_capacitance
                .farads(),
            packet
                .compact_packet
                .loads
                .drain_y_load_capacitance
                .farads(),
        ))
        .expect("scalar output midpoint load remains finite and nonnegative")
    } else {
        packet.compact_packet.loads.drain_x_load_capacitance
    }
}

fn build_network(
    packet: &SquarebitNativeOperatorPacket,
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
) -> NativeCircuitNetwork {
    let mut ports = Vec::new();
    let mut nets = Vec::new();
    let mut instances = Vec::new();
    let mut routes = Vec::new();
    let mut classifiers = Vec::new();
    let mut shared_elements = Vec::new();

    let port_specs = operator_ports(operator, blueprint.observed_output_mode);
    for (name, direction, signal_kind) in &port_specs {
        let net_name = format!("port-{name}");
        let (load_capacitance, paired_load_capacitance) = if *direction == PortDirection::Input {
            scalar_net_load(Capacitance::zero())
        } else if *signal_kind == SignalKind::Vector {
            vector_net_loads(packet)
        } else {
            scalar_net_load(scalar_output_net_load(packet, operator, blueprint))
        };
        ports.push(NativeCircuitPort {
            name: (*name).to_owned(),
            direction: *direction,
            signal_kind: *signal_kind,
            net: net_name.clone(),
        });
        nets.push(NativeCircuitNet {
            name: net_name,
            signal_kind: *signal_kind,
            boundary: NetBoundary::External,
            load_capacitance,
            paired_load_capacitance,
        });
    }

    let mut internal_output_net = if operator.declared_output_kind() == SignalKind::Vector
        && blueprint.observed_output_mode == ObservedOutputMode::DeclaredContract
    {
        "logic-q".to_owned()
    } else {
        "logic-scalar".to_owned()
    };
    if operator == SquarebitNativeOperator::CmpXy {
        internal_output_net = "logic-mask".to_owned();
    }

    let internal_output_kind = if operator == SquarebitNativeOperator::CmpXy
        || blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse
    {
        SignalKind::Vector
    } else {
        operator.declared_output_kind()
    };
    let (internal_load_capacitance, internal_paired_load_capacitance) =
        if internal_output_kind == SignalKind::Vector {
            vector_net_loads(packet)
        } else {
            scalar_net_load(scalar_output_net_load(packet, operator, blueprint))
        };
    nets.push(NativeCircuitNet {
        name: internal_output_net.clone(),
        signal_kind: internal_output_kind,
        boundary: NetBoundary::Internal,
        load_capacitance: internal_load_capacitance,
        paired_load_capacitance: internal_paired_load_capacitance,
    });

    if !matches!(
        blueprint.kind,
        OperatorImplementationKind::VectorSquaresistor
            | OperatorImplementationKind::IdealZeroCouplingVector
            | OperatorImplementationKind::NegativeNoAreaSharingVector
            | OperatorImplementationKind::NegativeDuplicatedSenseRouting
            | OperatorImplementationKind::NegativeRouteCoupledZeroDevice
            | OperatorImplementationKind::NegativeScalarDualGate
            | OperatorImplementationKind::NegativeThroughputClockRegression
            | OperatorImplementationKind::NegativeSwapRoutingDominated
    ) {
        for input in input_vector_port_names(operator) {
            let scalar_x = format!("{input}-x");
            let scalar_y = format!("{input}-y");
            nets.push(NativeCircuitNet {
                name: scalar_x.clone(),
                signal_kind: SignalKind::Scalar,
                boundary: NetBoundary::Internal,
                load_capacitance: packet.compact_packet.channel_x.input_capacitance,
                paired_load_capacitance: None,
            });
            nets.push(NativeCircuitNet {
                name: scalar_y.clone(),
                signal_kind: SignalKind::Scalar,
                boundary: NetBoundary::Internal,
                load_capacitance: packet.compact_packet.channel_y.input_capacitance,
                paired_load_capacitance: None,
            });
            instances.push(NativeCircuitInstance {
                name: format!("unpack-{input}"),
                kind: NativeCircuitInstanceKind::BoundaryUnpack,
                vector_devices: 0,
                conventional_transistors: 4,
                pins: vec![
                    NativeCircuitPin {
                        name: "vin".to_owned(),
                        direction: PortDirection::Input,
                        signal_kind: SignalKind::Vector,
                        net: format!("port-{input}"),
                    },
                    NativeCircuitPin {
                        name: "x".to_owned(),
                        direction: PortDirection::Output,
                        signal_kind: SignalKind::Scalar,
                        net: scalar_x,
                    },
                    NativeCircuitPin {
                        name: "y".to_owned(),
                        direction: PortDirection::Output,
                        signal_kind: SignalKind::Scalar,
                        net: scalar_y,
                    },
                ],
            });
        }
    }

    instances.push(NativeCircuitInstance {
        name: "logic-core".to_owned(),
        kind: if blueprint.vector_device_instances > 0 {
            NativeCircuitInstanceKind::VectorLogicCore
        } else {
            NativeCircuitInstanceKind::ScalarLogicCluster
        },
        vector_devices: blueprint.vector_device_instances,
        conventional_transistors: blueprint.logic_transistors,
        pins: logic_pins(operator, blueprint, &internal_output_net),
    });

    if blueprint.vector_classifier_count > 0 {
        let output_net = if operator == SquarebitNativeOperator::CmpXy {
            "mask-classified".to_owned()
        } else {
            "port-q".to_owned()
        };
        if operator == SquarebitNativeOperator::CmpXy {
            nets.push(NativeCircuitNet {
                name: output_net.clone(),
                signal_kind: SignalKind::Vector,
                boundary: NetBoundary::Internal,
                load_capacitance: packet.compact_packet.loads.drain_x_load_capacitance,
                paired_load_capacitance: Some(packet.compact_packet.loads.drain_y_load_capacitance),
            });
        }
        classifiers.push(NativeOutputClassifier {
            name: "vector-classifier".to_owned(),
            kind: NativeOutputClassifierKind::VectorThreshold,
            input_net: internal_output_net.clone(),
            output_net: output_net.clone(),
        });
        instances.push(NativeCircuitInstance {
            name: "vector-classifier".to_owned(),
            kind: NativeCircuitInstanceKind::VectorClassifier,
            vector_devices: 0,
            conventional_transistors: 0,
            pins: vec![
                NativeCircuitPin {
                    name: "in".to_owned(),
                    direction: PortDirection::Input,
                    signal_kind: SignalKind::Vector,
                    net: internal_output_net.clone(),
                },
                NativeCircuitPin {
                    name: "out".to_owned(),
                    direction: PortDirection::Output,
                    signal_kind: SignalKind::Vector,
                    net: output_net,
                },
            ],
        });
    }

    if blueprint.scalar_classifier_count > 0 {
        if operator.declared_output_kind() == SignalKind::Vector
            && blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse
        {
            classifiers.push(NativeOutputClassifier {
                name: "scalar-collapse".to_owned(),
                kind: NativeOutputClassifierKind::ScalarCollapse,
                input_net: internal_output_net.clone(),
                output_net: "port-q_scalar".to_owned(),
            });
            instances.push(NativeCircuitInstance {
                name: "scalar-classifier".to_owned(),
                kind: NativeCircuitInstanceKind::ScalarClassifier,
                vector_devices: 0,
                conventional_transistors: blueprint.scalar_classifier_count * 4,
                pins: vec![
                    NativeCircuitPin {
                        name: "in".to_owned(),
                        direction: PortDirection::Input,
                        signal_kind: SignalKind::Vector,
                        net: internal_output_net.clone(),
                    },
                    NativeCircuitPin {
                        name: "out".to_owned(),
                        direction: PortDirection::Output,
                        signal_kind: SignalKind::Scalar,
                        net: "port-q_scalar".to_owned(),
                    },
                ],
            });
        } else if operator.declared_output_kind() == SignalKind::Scalar {
            classifiers.push(NativeOutputClassifier {
                name: "scalar-equality".to_owned(),
                kind: NativeOutputClassifierKind::ScalarEquality,
                input_net: if operator == SquarebitNativeOperator::CmpXy
                    && blueprint.vector_classifier_count > 0
                {
                    "mask-classified".to_owned()
                } else {
                    internal_output_net.clone()
                },
                output_net: "port-eq".to_owned(),
            });
            instances.push(NativeCircuitInstance {
                name: "scalar-classifier".to_owned(),
                kind: NativeCircuitInstanceKind::ScalarClassifier,
                vector_devices: 0,
                conventional_transistors: blueprint.scalar_classifier_count * 4,
                pins: vec![
                    NativeCircuitPin {
                        name: "in".to_owned(),
                        direction: PortDirection::Input,
                        signal_kind: if operator == SquarebitNativeOperator::CmpXy
                            && blueprint.vector_classifier_count > 0
                        {
                            SignalKind::Vector
                        } else {
                            internal_net_signal(operator, blueprint)
                        },
                        net: if operator == SquarebitNativeOperator::CmpXy
                            && blueprint.vector_classifier_count > 0
                        {
                            "mask-classified".to_owned()
                        } else {
                            internal_output_net.clone()
                        },
                    },
                    NativeCircuitPin {
                        name: "out".to_owned(),
                        direction: PortDirection::Output,
                        signal_kind: SignalKind::Scalar,
                        net: "port-eq".to_owned(),
                    },
                ],
            });
        } else {
            let duplicate_net_prefix = if blueprint.boundary_pack_instances > 0 {
                "q"
            } else {
                "sense"
            };
            if blueprint.boundary_pack_instances == 0 {
                for axis in ["x", "y"] {
                    nets.push(NativeCircuitNet {
                        name: format!("{duplicate_net_prefix}-{axis}"),
                        signal_kind: SignalKind::Scalar,
                        boundary: NetBoundary::Internal,
                        load_capacitance: if axis == "x" {
                            packet.compact_packet.loads.drain_x_load_capacitance
                        } else {
                            packet.compact_packet.loads.drain_y_load_capacitance
                        },
                        paired_load_capacitance: None,
                    });
                }
            }
            for axis in ["x", "y"] {
                classifiers.push(NativeOutputClassifier {
                    name: format!("scalar-threshold-{axis}"),
                    kind: NativeOutputClassifierKind::ScalarThreshold,
                    input_net: internal_output_net.clone(),
                    output_net: format!("{duplicate_net_prefix}-{axis}"),
                });
                instances.push(NativeCircuitInstance {
                    name: format!("scalar-classifier-{axis}"),
                    kind: NativeCircuitInstanceKind::ScalarClassifier,
                    vector_devices: 0,
                    conventional_transistors: 4,
                    pins: vec![
                        NativeCircuitPin {
                            name: "in".to_owned(),
                            direction: PortDirection::Input,
                            signal_kind: SignalKind::Vector,
                            net: internal_output_net.clone(),
                        },
                        NativeCircuitPin {
                            name: "out".to_owned(),
                            direction: PortDirection::Output,
                            signal_kind: SignalKind::Scalar,
                            net: format!("{duplicate_net_prefix}-{axis}"),
                        },
                    ],
                });
            }
        }
    }

    if blueprint.boundary_pack_instances > 0 {
        nets.push(NativeCircuitNet {
            name: "q-x".to_owned(),
            signal_kind: SignalKind::Scalar,
            boundary: NetBoundary::Internal,
            load_capacitance: packet.compact_packet.loads.drain_x_load_capacitance,
            paired_load_capacitance: None,
        });
        nets.push(NativeCircuitNet {
            name: "q-y".to_owned(),
            signal_kind: SignalKind::Scalar,
            boundary: NetBoundary::Internal,
            load_capacitance: packet.compact_packet.loads.drain_y_load_capacitance,
            paired_load_capacitance: None,
        });
        instances.push(NativeCircuitInstance {
            name: "pack-q".to_owned(),
            kind: NativeCircuitInstanceKind::BoundaryPack,
            vector_devices: 0,
            conventional_transistors: 4,
            pins: vec![
                NativeCircuitPin {
                    name: "x".to_owned(),
                    direction: PortDirection::Input,
                    signal_kind: SignalKind::Scalar,
                    net: "q-x".to_owned(),
                },
                NativeCircuitPin {
                    name: "y".to_owned(),
                    direction: PortDirection::Input,
                    signal_kind: SignalKind::Scalar,
                    net: "q-y".to_owned(),
                },
                NativeCircuitPin {
                    name: "vout".to_owned(),
                    direction: PortDirection::Output,
                    signal_kind: SignalKind::Vector,
                    net: "port-q".to_owned(),
                },
            ],
        });
    }

    let route_net =
        if operator == SquarebitNativeOperator::CmpXy && blueprint.vector_classifier_count > 0 {
            "mask-classified"
        } else {
            internal_output_net.as_str()
        };
    for index in 0..blueprint.route_segments {
        let cross = index < blueprint.cross_route_segments;
        routes.push(NativeRouteSegment {
            name: format!("route-{index}"),
            net: route_net.to_owned(),
            length: if cross {
                packet.coefficients.cross_route_length
            } else {
                packet.coefficients.local_route_length
            },
            capacitance: packet.compact_packet.loads.drain_x_load_capacitance,
            delay: packet.coefficients.route_segment_delay,
            crossings: u32::from(cross),
            buffers: u32::from(index < blueprint.route_buffers),
            shared_name: Some("shared-route".to_owned()),
        });
    }

    if blueprint.vector_device_instances > 0 {
        shared_elements.push(NamedSharedElement {
            name: "shared-source".to_owned(),
            kind: SharedElementKind::SharedSource,
            members: vec!["logic-core".to_owned()],
        });
        shared_elements.push(NamedSharedElement {
            name: "shared-body".to_owned(),
            kind: SharedElementKind::SharedBody,
            members: vec!["logic-core".to_owned()],
        });
        shared_elements.push(NamedSharedElement {
            name: "shared-thermal".to_owned(),
            kind: SharedElementKind::SharedThermal,
            members: vec!["logic-core".to_owned()],
        });
    }
    if blueprint.route_segments > 0 {
        shared_elements.push(NamedSharedElement {
            name: "shared-route".to_owned(),
            kind: SharedElementKind::SharedRoute,
            members: routes.iter().map(|route| route.name.clone()).collect(),
        });
    }
    if operator == SquarebitNativeOperator::MuxXy {
        shared_elements.push(NamedSharedElement {
            name: "shared-select".to_owned(),
            kind: SharedElementKind::SharedSelect,
            members: vec!["logic-core".to_owned()],
        });
    }
    if blueprint.vector_classifier_count > 0 || blueprint.scalar_classifier_count > 0 {
        shared_elements.push(NamedSharedElement {
            name: "shared-sense".to_owned(),
            kind: SharedElementKind::SharedSense,
            members: instances
                .iter()
                .filter(|instance| {
                    matches!(
                        instance.kind,
                        NativeCircuitInstanceKind::VectorClassifier
                            | NativeCircuitInstanceKind::ScalarClassifier
                    )
                })
                .map(|instance| instance.name.clone())
                .collect(),
        });
    }

    NativeCircuitNetwork {
        operator,
        candidate: blueprint.kind,
        ports,
        instances,
        nets,
        routes,
        classifiers,
        shared_elements,
        external_scalar_boundary_nets: blueprint.external_scalar_boundary_nets,
    }
}

fn determine_native_admission(
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    supports_declared_contract: bool,
) -> NativeAdmission {
    if !candidate.native_claim() {
        return NativeAdmission::ControlBaseline;
    }
    if !supports_declared_contract {
        return NativeAdmission::Rejected {
            reason: format!(
                "{} collapses the declared {} output contract",
                candidate.label(),
                operator.declared_output_kind().label()
            ),
        };
    }
    if network.external_scalar_boundary_nets > 0 {
        return NativeAdmission::Rejected {
            reason: "implementation unpacks to scalar wires outside the declared cell boundary"
                .to_owned(),
        };
    }
    if blueprint.base_control != SquaresistorControlMode::CoupledVectorDevice {
        return NativeAdmission::Rejected {
            reason: "native vector claim lacks coupled-device characterization".to_owned(),
        };
    }
    NativeAdmission::Admitted
}

fn validate_network(
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    network: &NativeCircuitNetwork,
) -> NativeResult<()> {
    validate_unique_strings(
        operator,
        candidate,
        "port",
        network.ports.iter().map(|port| port.name.as_str()),
    )?;
    validate_unique_strings(
        operator,
        candidate,
        "instance",
        network
            .instances
            .iter()
            .map(|instance| instance.name.as_str()),
    )?;
    validate_unique_strings(
        operator,
        candidate,
        "net",
        network.nets.iter().map(|net| net.name.as_str()),
    )?;
    validate_unique_strings(
        operator,
        candidate,
        "route",
        network.routes.iter().map(|route| route.name.as_str()),
    )?;
    validate_unique_strings(
        operator,
        candidate,
        "classifier",
        network
            .classifiers
            .iter()
            .map(|classifier| classifier.name.as_str()),
    )?;
    let known_nets = network
        .nets
        .iter()
        .map(|net| (net.name.as_str(), net.signal_kind))
        .collect::<std::collections::BTreeMap<_, _>>();
    for port in &network.ports {
        let Some(net_kind) = known_nets.get(port.net.as_str()) else {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!("port {} references missing net {}", port.name, port.net),
            });
        };
        if *net_kind != port.signal_kind {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!(
                    "port {} kind {} disagrees with net {} kind {}",
                    port.name,
                    port.signal_kind.label(),
                    port.net,
                    net_kind.label()
                ),
            });
        }
    }
    for instance in &network.instances {
        for pin in &instance.pins {
            let Some(net_kind) = known_nets.get(pin.net.as_str()) else {
                return Err(SquarebitNativeOperatorError::InvalidNetwork {
                    operator: operator.label(),
                    candidate: candidate.label(),
                    reason: format!(
                        "instance {} pin {} references missing net {}",
                        instance.name, pin.name, pin.net
                    ),
                });
            };
            if *net_kind != pin.signal_kind {
                return Err(SquarebitNativeOperatorError::InvalidNetwork {
                    operator: operator.label(),
                    candidate: candidate.label(),
                    reason: format!(
                        "instance {} pin {} kind {} disagrees with net {} kind {}",
                        instance.name,
                        pin.name,
                        pin.signal_kind.label(),
                        pin.net,
                        net_kind.label()
                    ),
                });
            }
        }
    }
    for route in &network.routes {
        if !known_nets.contains_key(route.net.as_str()) {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!("route {} references missing net {}", route.name, route.net),
            });
        }
    }
    for classifier in &network.classifiers {
        if !known_nets.contains_key(classifier.input_net.as_str())
            || !known_nets.contains_key(classifier.output_net.as_str())
        {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!(
                    "classifier {} references missing net {} or {}",
                    classifier.name, classifier.input_net, classifier.output_net
                ),
            });
        }
    }
    let logic_core = network
        .instances
        .iter()
        .find(|instance| instance.name == "logic-core")
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidNetwork {
            operator: operator.label(),
            candidate: candidate.label(),
            reason: "missing logic-core instance".to_owned(),
        })?;
    match logic_core.kind {
        NativeCircuitInstanceKind::VectorLogicCore => {
            if logic_core.vector_devices == 0 {
                return Err(SquarebitNativeOperatorError::InvalidNetwork {
                    operator: operator.label(),
                    candidate: candidate.label(),
                    reason: "vector logic core must retain at least one vector device".to_owned(),
                });
            }
            let required_support = required_vector_support_transistors(operator_profile(operator));
            if logic_core.conventional_transistors < required_support {
                return Err(SquarebitNativeOperatorError::InvalidNetwork {
                    operator: operator.label(),
                    candidate: candidate.label(),
                    reason: format!(
                        "vector logic core needs declared complementary support of at least {required_support} conventional transistors"
                    ),
                });
            }
        }
        NativeCircuitInstanceKind::ScalarLogicCluster => {
            if logic_core.vector_devices != 0 {
                return Err(SquarebitNativeOperatorError::InvalidNetwork {
                    operator: operator.label(),
                    candidate: candidate.label(),
                    reason: "scalar logic cluster cannot retain vector-device count".to_owned(),
                });
            }
        }
        _ => {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: "logic-core instance must be a vector core or scalar logic cluster"
                    .to_owned(),
            });
        }
    }
    Ok(())
}

fn validate_unique_strings<'a>(
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    label: &str,
    values: impl IntoIterator<Item = &'a str>,
) -> NativeResult<()> {
    let mut seen = BTreeSet::new();
    for value in values {
        if value.is_empty() {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!("{label} name must be nonempty"),
            });
        }
        if !seen.insert(value.to_owned()) {
            return Err(SquarebitNativeOperatorError::InvalidNetwork {
                operator: operator.label(),
                candidate: candidate.label(),
                reason: format!("duplicate {label} name {value}"),
            });
        }
    }
    Ok(())
}

fn candidate_kinds(operator: SquarebitNativeOperator) -> Vec<OperatorImplementationKind> {
    let mut candidates = vec![
        OperatorImplementationKind::VectorSquaresistor,
        OperatorImplementationKind::IdealZeroCouplingVector,
        OperatorImplementationKind::ConventionalSeparateLanes,
        OperatorImplementationKind::ConventionalPacked,
        OperatorImplementationKind::ConventionalFactored,
        OperatorImplementationKind::NegativeNoAreaSharingVector,
        OperatorImplementationKind::NegativeDuplicatedSenseRouting,
        OperatorImplementationKind::NegativeRouteCoupledZeroDevice,
    ];
    if operator.declared_output_kind() == SignalKind::Vector {
        candidates.push(OperatorImplementationKind::NegativeScalarDualGate);
    }
    if operator == SquarebitNativeOperator::MuxXy {
        candidates.push(OperatorImplementationKind::NegativeThroughputClockRegression);
    }
    if operator == SquarebitNativeOperator::Swap {
        candidates.push(OperatorImplementationKind::NegativeSwapRoutingDominated);
    }
    candidates
}

fn candidate_purpose(candidate: OperatorImplementationKind) -> &'static str {
    match candidate {
        OperatorImplementationKind::VectorSquaresistor => {
            "coupled vector candidate characterized from the named WP-SQ-062 compact packet"
        }
        OperatorImplementationKind::IdealZeroCouplingVector => {
            "native vector topology with exact zero device coupling control"
        }
        OperatorImplementationKind::ConventionalSeparateLanes => {
            "two independently placed ordinary owner lanes"
        }
        OperatorImplementationKind::ConventionalPacked => {
            "packed ordinary control with shared infrastructure and no direct cross gate"
        }
        OperatorImplementationKind::ConventionalFactored => {
            "strongest ordinary packed or factored owner implementation"
        }
        OperatorImplementationKind::NegativeNoAreaSharingVector => {
            "negative control retaining vector behavior while removing area-sharing credit"
        }
        OperatorImplementationKind::NegativeDuplicatedSenseRouting => {
            "negative control charging duplicated sensing and routing after perfect device sharing"
        }
        OperatorImplementationKind::NegativeRouteCoupledZeroDevice => {
            "negative control with zero device coupling but realistic routed coupling"
        }
        OperatorImplementationKind::NegativeScalarDualGate => {
            "negative control collapsing a vector result into one scalar observation"
        }
        OperatorImplementationKind::NegativeThroughputClockRegression => {
            "negative control where launch interval improves while clock period regresses"
        }
        OperatorImplementationKind::NegativeSwapRoutingDominated => {
            "negative control where swap routing dominates logic"
        }
    }
}

fn required_vector_support_transistors(profile: OperatorProfile) -> u32 {
    if profile.vector_device_instances == 0 {
        0
    } else {
        profile
            .factored_logic_transistors
            .saturating_sub(profile.vector_device_instances.saturating_mul(2))
            .max(4)
    }
}

fn candidate_blueprint(
    operator: SquarebitNativeOperator,
    profile: OperatorProfile,
    candidate: OperatorImplementationKind,
) -> CandidateBlueprint {
    let output_scalar = matches!(operator.declared_output_kind(), SignalKind::Scalar);
    let vector_support_transistors = required_vector_support_transistors(profile);
    match candidate {
        OperatorImplementationKind::VectorSquaresistor => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: u32::from(!output_scalar) + u32::from(output_scalar),
            scalar_classifier_count: u32::from(output_scalar),
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::IdealZeroCouplingVector => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::IndependentPair,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: u32::from(!output_scalar) + u32::from(output_scalar),
            scalar_classifier_count: u32::from(output_scalar),
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::ConventionalSeparateLanes => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::MatchedSeparateTransistors,
            logic_depth: profile.separate_logic_depth,
            vector_device_instances: 0,
            logic_transistors: profile.separate_logic_transistors,
            vector_classifier_count: 0,
            scalar_classifier_count: if output_scalar { 1 } else { 2 },
            boundary_unpack_instances: profile.input_vector_ports,
            boundary_pack_instances: u32::from(!output_scalar),
            external_scalar_boundary_nets: (profile.input_vector_ports * 2
                + u32::from(!output_scalar) * 2)
                as usize,
            route_segments: profile.ordinary_route_segments + profile.cross_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.separate_issue_interval,
            sharing_credit: SharingCredit::None,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::ConventionalPacked => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::SharedInfrastructureNoCrossGate,
            logic_depth: profile.packed_logic_depth,
            vector_device_instances: 0,
            logic_transistors: profile.packed_logic_transistors,
            vector_classifier_count: 0,
            scalar_classifier_count: if output_scalar { 1 } else { 2 },
            boundary_unpack_instances: profile.input_vector_ports,
            boundary_pack_instances: u32::from(!output_scalar),
            external_scalar_boundary_nets: (profile.input_vector_ports * 2
                + u32::from(!output_scalar) * 2)
                as usize,
            route_segments: profile.ordinary_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.packed_issue_interval,
            sharing_credit: SharingCredit::Packed,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::ConventionalFactored => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::SharedInfrastructureNoCrossGate,
            logic_depth: profile.factored_logic_depth,
            vector_device_instances: 0,
            logic_transistors: profile.factored_logic_transistors,
            vector_classifier_count: 0,
            scalar_classifier_count: if output_scalar { 1 } else { 2 },
            boundary_unpack_instances: profile.input_vector_ports,
            boundary_pack_instances: u32::from(!output_scalar),
            external_scalar_boundary_nets: (profile.input_vector_ports * 2
                + u32::from(!output_scalar) * 2)
                as usize,
            route_segments: profile
                .ordinary_route_segments
                .saturating_sub(1)
                .max(profile.cross_route_segments)
                .max(1),
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.factored_issue_interval,
            sharing_credit: SharingCredit::Factored,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::NegativeNoAreaSharingVector => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: u32::from(!output_scalar) + u32::from(output_scalar),
            scalar_classifier_count: u32::from(output_scalar),
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::None,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::NegativeDuplicatedSenseRouting => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: u32::from(output_scalar),
            scalar_classifier_count: if output_scalar { 1 } else { 2 },
            boundary_unpack_instances: 0,
            boundary_pack_instances: u32::from(!output_scalar),
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments * 2,
            cross_route_segments: profile.cross_route_segments * 2,
            route_buffers: profile.route_buffers + 1,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::NegativeRouteCoupledZeroDevice => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::IndependentPair,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: u32::from(!output_scalar) + u32::from(output_scalar),
            scalar_classifier_count: u32::from(output_scalar),
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments + profile.cross_route_segments.max(1),
            cross_route_segments: profile.cross_route_segments.max(1),
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: true,
            clock_regression: false,
        },
        OperatorImplementationKind::NegativeScalarDualGate => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: 0,
            scalar_classifier_count: 1,
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::ScalarCollapse,
            route_coupling_only: false,
            clock_regression: false,
        },
        OperatorImplementationKind::NegativeThroughputClockRegression => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth + 1,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: 1,
            scalar_classifier_count: 0,
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments + 1,
            cross_route_segments: profile.cross_route_segments,
            route_buffers: profile.route_buffers + 1,
            issue_interval_cycles: 1,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: false,
            clock_regression: true,
        },
        OperatorImplementationKind::NegativeSwapRoutingDominated => CandidateBlueprint {
            kind: candidate,
            base_control: SquaresistorControlMode::CoupledVectorDevice,
            logic_depth: profile.vector_logic_depth,
            vector_device_instances: profile.vector_device_instances,
            logic_transistors: vector_support_transistors,
            vector_classifier_count: 1,
            scalar_classifier_count: 0,
            boundary_unpack_instances: 0,
            boundary_pack_instances: 0,
            external_scalar_boundary_nets: 0,
            route_segments: profile.vector_route_segments + 4,
            cross_route_segments: profile.cross_route_segments + 4,
            route_buffers: profile.route_buffers + 2,
            issue_interval_cycles: profile.vector_issue_interval,
            sharing_credit: SharingCredit::Vector,
            observed_output_mode: ObservedOutputMode::DeclaredContract,
            route_coupling_only: true,
            clock_regression: false,
        },
    }
}

fn operator_profile(operator: SquarebitNativeOperator) -> OperatorProfile {
    match operator {
        SquarebitNativeOperator::BufXy => OperatorProfile {
            family: OperatorFamily::Unary,
            vector_logic_depth: 1,
            separate_logic_depth: 1,
            packed_logic_depth: 1,
            factored_logic_depth: 1,
            vector_device_instances: 1,
            separate_logic_transistors: 8,
            packed_logic_transistors: 6,
            factored_logic_transistors: 6,
            vector_route_segments: 1,
            ordinary_route_segments: 2,
            cross_route_segments: 0,
            route_buffers: 0,
            input_vector_ports: 1,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::NotXy => OperatorProfile {
            family: OperatorFamily::Unary,
            vector_logic_depth: 1,
            separate_logic_depth: 1,
            packed_logic_depth: 1,
            factored_logic_depth: 1,
            vector_device_instances: 1,
            separate_logic_transistors: 4,
            packed_logic_transistors: 4,
            factored_logic_transistors: 4,
            vector_route_segments: 1,
            ordinary_route_segments: 2,
            cross_route_segments: 0,
            route_buffers: 0,
            input_vector_ports: 1,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::AndXy | SquarebitNativeOperator::OrXy => OperatorProfile {
            family: OperatorFamily::Binary,
            vector_logic_depth: 2,
            separate_logic_depth: 2,
            packed_logic_depth: 2,
            factored_logic_depth: 2,
            vector_device_instances: 2,
            separate_logic_transistors: 12,
            packed_logic_transistors: 12,
            factored_logic_transistors: 10,
            vector_route_segments: 2,
            ordinary_route_segments: 3,
            cross_route_segments: 0,
            route_buffers: 0,
            input_vector_ports: 2,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::XorXy => OperatorProfile {
            family: OperatorFamily::Binary,
            vector_logic_depth: 3,
            separate_logic_depth: 3,
            packed_logic_depth: 3,
            factored_logic_depth: 2,
            vector_device_instances: 3,
            separate_logic_transistors: 16,
            packed_logic_transistors: 16,
            factored_logic_transistors: 14,
            vector_route_segments: 2,
            ordinary_route_segments: 3,
            cross_route_segments: 0,
            route_buffers: 0,
            input_vector_ports: 2,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::FlipX | SquarebitNativeOperator::FlipY => OperatorProfile {
            family: OperatorFamily::Unary,
            vector_logic_depth: 1,
            separate_logic_depth: 1,
            packed_logic_depth: 1,
            factored_logic_depth: 1,
            vector_device_instances: 1,
            separate_logic_transistors: 6,
            packed_logic_transistors: 6,
            factored_logic_transistors: 5,
            vector_route_segments: 1,
            ordinary_route_segments: 2,
            cross_route_segments: 0,
            route_buffers: 0,
            input_vector_ports: 1,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::Swap => OperatorProfile {
            family: OperatorFamily::Unary,
            vector_logic_depth: 1,
            separate_logic_depth: 1,
            packed_logic_depth: 1,
            factored_logic_depth: 1,
            vector_device_instances: 1,
            separate_logic_transistors: 4,
            packed_logic_transistors: 4,
            factored_logic_transistors: 4,
            vector_route_segments: 2,
            ordinary_route_segments: 2,
            cross_route_segments: 2,
            route_buffers: 1,
            input_vector_ports: 1,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::RotR | SquarebitNativeOperator::RotL => OperatorProfile {
            family: OperatorFamily::Unary,
            vector_logic_depth: 2,
            separate_logic_depth: 2,
            packed_logic_depth: 2,
            factored_logic_depth: 2,
            vector_device_instances: 2,
            separate_logic_transistors: 6,
            packed_logic_transistors: 6,
            factored_logic_transistors: 6,
            vector_route_segments: 2,
            ordinary_route_segments: 2,
            cross_route_segments: 2,
            route_buffers: 1,
            input_vector_ports: 1,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
        SquarebitNativeOperator::CflipXFromY | SquarebitNativeOperator::CflipYFromX => {
            OperatorProfile {
                family: OperatorFamily::Unary,
                vector_logic_depth: 2,
                separate_logic_depth: 2,
                packed_logic_depth: 2,
                factored_logic_depth: 2,
                vector_device_instances: 2,
                separate_logic_transistors: 12,
                packed_logic_transistors: 12,
                factored_logic_transistors: 10,
                vector_route_segments: 2,
                ordinary_route_segments: 2,
                cross_route_segments: 1,
                route_buffers: 1,
                input_vector_ports: 1,
                vector_issue_interval: 1,
                separate_issue_interval: 1,
                packed_issue_interval: 1,
                factored_issue_interval: 1,
            }
        }
        SquarebitNativeOperator::MuxXy => OperatorProfile {
            family: OperatorFamily::Mux,
            vector_logic_depth: 2,
            separate_logic_depth: 2,
            packed_logic_depth: 2,
            factored_logic_depth: 2,
            vector_device_instances: 2,
            separate_logic_transistors: 16,
            packed_logic_transistors: 14,
            factored_logic_transistors: 12,
            vector_route_segments: 3,
            ordinary_route_segments: 4,
            cross_route_segments: 0,
            route_buffers: 1,
            input_vector_ports: 2,
            vector_issue_interval: 1,
            separate_issue_interval: 2,
            packed_issue_interval: 2,
            factored_issue_interval: 2,
        },
        SquarebitNativeOperator::CmpXy => OperatorProfile {
            family: OperatorFamily::Compare,
            vector_logic_depth: 2,
            separate_logic_depth: 2,
            packed_logic_depth: 2,
            factored_logic_depth: 2,
            vector_device_instances: 2,
            separate_logic_transistors: 12,
            packed_logic_transistors: 12,
            factored_logic_transistors: 10,
            vector_route_segments: 2,
            ordinary_route_segments: 3,
            cross_route_segments: 0,
            route_buffers: 1,
            input_vector_ports: 2,
            vector_issue_interval: 1,
            separate_issue_interval: 1,
            packed_issue_interval: 1,
            factored_issue_interval: 1,
        },
    }
}

fn logic_pins(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    internal_output_net: &str,
) -> Vec<NativeCircuitPin> {
    let mut pins = Vec::new();
    for input in operator_ports(operator, blueprint.observed_output_mode)
        .into_iter()
        .filter(|(_, direction, _)| *direction == PortDirection::Input)
    {
        let (name, _, signal_kind) = input;
        if blueprint.vector_device_instances > 0 || signal_kind == SignalKind::Scalar {
            pins.push(NativeCircuitPin {
                name: name.to_owned(),
                direction: PortDirection::Input,
                signal_kind,
                net: format!("port-{name}"),
            });
        } else {
            for axis in ["x", "y"] {
                pins.push(NativeCircuitPin {
                    name: format!("{name}.{axis}"),
                    direction: PortDirection::Input,
                    signal_kind: SignalKind::Scalar,
                    net: format!("{name}-{axis}"),
                });
            }
        }
    }
    pins.push(NativeCircuitPin {
        name: "out".to_owned(),
        direction: PortDirection::Output,
        signal_kind: internal_net_signal(operator, blueprint),
        net: internal_output_net.to_owned(),
    });
    pins
}

fn internal_net_signal(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
) -> SignalKind {
    if operator == SquarebitNativeOperator::CmpXy
        || blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse
    {
        SignalKind::Vector
    } else {
        operator.declared_output_kind()
    }
}

fn operator_ports(
    operator: SquarebitNativeOperator,
    observed_output_mode: ObservedOutputMode,
) -> Vec<(&'static str, PortDirection, SignalKind)> {
    match operator {
        SquarebitNativeOperator::BufXy
        | SquarebitNativeOperator::NotXy
        | SquarebitNativeOperator::FlipX
        | SquarebitNativeOperator::FlipY
        | SquarebitNativeOperator::Swap
        | SquarebitNativeOperator::RotR
        | SquarebitNativeOperator::RotL
        | SquarebitNativeOperator::CflipXFromY
        | SquarebitNativeOperator::CflipYFromX => vec![
            ("a", PortDirection::Input, SignalKind::Vector),
            (
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    "q_scalar"
                } else {
                    "q"
                },
                PortDirection::Output,
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    SignalKind::Scalar
                } else {
                    SignalKind::Vector
                },
            ),
        ],
        SquarebitNativeOperator::AndXy
        | SquarebitNativeOperator::OrXy
        | SquarebitNativeOperator::XorXy => vec![
            ("a", PortDirection::Input, SignalKind::Vector),
            ("b", PortDirection::Input, SignalKind::Vector),
            (
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    "q_scalar"
                } else {
                    "q"
                },
                PortDirection::Output,
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    SignalKind::Scalar
                } else {
                    SignalKind::Vector
                },
            ),
        ],
        SquarebitNativeOperator::MuxXy => vec![
            ("d0", PortDirection::Input, SignalKind::Vector),
            ("d1", PortDirection::Input, SignalKind::Vector),
            ("sel", PortDirection::Input, SignalKind::Scalar),
            (
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    "q_scalar"
                } else {
                    "q"
                },
                PortDirection::Output,
                if observed_output_mode == ObservedOutputMode::ScalarCollapse {
                    SignalKind::Scalar
                } else {
                    SignalKind::Vector
                },
            ),
        ],
        SquarebitNativeOperator::CmpXy => vec![
            ("a", PortDirection::Input, SignalKind::Vector),
            ("b", PortDirection::Input, SignalKind::Vector),
            ("eq", PortDirection::Output, SignalKind::Scalar),
        ],
    }
}

fn input_vector_port_names(operator: SquarebitNativeOperator) -> Vec<&'static str> {
    operator_ports(operator, ObservedOutputMode::DeclaredContract)
        .into_iter()
        .filter_map(|(name, direction, signal_kind)| {
            (direction == PortDirection::Input && signal_kind == SignalKind::Vector).then_some(name)
        })
        .collect()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum CircuitSignalValue {
    Vector(SquaresistorState),
    Scalar(bool),
}

fn observed_output(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    scenario: &ScenarioModel,
    input: NativeOperatorInput,
) -> NativeResult<NativeOperatorOutput> {
    let mut net_values = seed_input_port_values(operator, network, input)?;
    for instance in &network.instances {
        match instance.kind {
            NativeCircuitInstanceKind::BoundaryUnpack => {
                apply_boundary_unpack(network, instance, &mut net_values)?;
            }
            NativeCircuitInstanceKind::VectorLogicCore
            | NativeCircuitInstanceKind::ScalarLogicCluster => {
                apply_logic_core(operator, blueprint, network, instance, &mut net_values)?;
            }
            NativeCircuitInstanceKind::VectorClassifier => {
                apply_vector_classifier(blueprint, network, scenario, instance, &mut net_values)?;
            }
            NativeCircuitInstanceKind::ScalarClassifier => {
                apply_scalar_classifier(blueprint, network, scenario, instance, &mut net_values)?;
            }
            NativeCircuitInstanceKind::BoundaryPack => {
                apply_boundary_pack(network, instance, &mut net_values)?;
            }
        }
    }
    read_output_port_value(network, &net_values)
}

fn seed_input_port_values(
    operator: SquarebitNativeOperator,
    network: &NativeCircuitNetwork,
    input: NativeOperatorInput,
) -> NativeResult<BTreeMap<String, CircuitSignalValue>> {
    let mut net_values = BTreeMap::new();
    match (operator, input) {
        (
            SquarebitNativeOperator::BufXy
            | SquarebitNativeOperator::NotXy
            | SquarebitNativeOperator::FlipX
            | SquarebitNativeOperator::FlipY
            | SquarebitNativeOperator::Swap
            | SquarebitNativeOperator::RotR
            | SquarebitNativeOperator::RotL
            | SquarebitNativeOperator::CflipXFromY
            | SquarebitNativeOperator::CflipYFromX,
            NativeOperatorInput::Unary { input },
        ) => {
            seed_port_value(
                network,
                &mut net_values,
                "a",
                PortDirection::Input,
                CircuitSignalValue::Vector(input),
            )?;
        }
        (
            SquarebitNativeOperator::AndXy
            | SquarebitNativeOperator::OrXy
            | SquarebitNativeOperator::XorXy
            | SquarebitNativeOperator::CmpXy,
            NativeOperatorInput::Binary { left, right },
        ) => {
            seed_port_value(
                network,
                &mut net_values,
                "a",
                PortDirection::Input,
                CircuitSignalValue::Vector(left),
            )?;
            seed_port_value(
                network,
                &mut net_values,
                "b",
                PortDirection::Input,
                CircuitSignalValue::Vector(right),
            )?;
        }
        (
            SquarebitNativeOperator::MuxXy,
            NativeOperatorInput::Mux {
                when_zero,
                when_one,
                select,
            },
        ) => {
            seed_port_value(
                network,
                &mut net_values,
                "d0",
                PortDirection::Input,
                CircuitSignalValue::Vector(when_zero),
            )?;
            seed_port_value(
                network,
                &mut net_values,
                "d1",
                PortDirection::Input,
                CircuitSignalValue::Vector(when_one),
            )?;
            seed_port_value(
                network,
                &mut net_values,
                "sel",
                PortDirection::Input,
                CircuitSignalValue::Scalar(select),
            )?;
        }
        _ => {
            return Err(SquarebitNativeOperatorError::InvalidOperatorInput {
                operator: operator.label(),
                reason: format!("expected {}", operator_input_shape(operator)),
            });
        }
    }
    Ok(net_values)
}

fn seed_port_value(
    network: &NativeCircuitNetwork,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
    port_name: &str,
    direction: PortDirection,
    value: CircuitSignalValue,
) -> NativeResult<()> {
    let port = find_port(network, port_name, direction)?;
    net_values.insert(port.net.clone(), value);
    Ok(())
}

fn apply_boundary_unpack(
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<()> {
    let input = read_vector_net(
        network,
        net_values,
        &instance_pin(network, instance, "vin", PortDirection::Input)?.net,
    )?;
    let (x, y) = input.bits();
    let x_pin = instance_pin(network, instance, "x", PortDirection::Output)?;
    let y_pin = instance_pin(network, instance, "y", PortDirection::Output)?;
    net_values.insert(x_pin.net.clone(), CircuitSignalValue::Scalar(x));
    net_values.insert(y_pin.net.clone(), CircuitSignalValue::Scalar(y));
    Ok(())
}

fn apply_logic_core(
    operator: SquarebitNativeOperator,
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<()> {
    let typed_input = logic_core_input(operator, network, instance, net_values)?;
    let output_pin = instance_pin(network, instance, "out", PortDirection::Output)?;
    let output = logic_core_output(operator, typed_input)?;
    let expected_kind = internal_net_signal(operator, blueprint);
    if signal_value_kind(output) != expected_kind || output_pin.signal_kind != expected_kind {
        return Err(invalid_network_error(
            network,
            format!(
                "logic-core output kind {} does not match declared internal kind {}",
                output_pin.signal_kind.label(),
                expected_kind.label()
            ),
        ));
    }
    net_values.insert(output_pin.net.clone(), output);
    Ok(())
}

fn classified_vector_state(
    blueprint: &CandidateBlueprint,
    scenario: &ScenarioModel,
    state: SquaresistorState,
) -> NativeResult<SquaresistorState> {
    if blueprint.vector_device_instances == 0 {
        Ok(state)
    } else {
        scenario
            .sweep(blueprint.base_control)
            .dc
            .states
            .iter()
            .find(|dc_state| dc_state.state == state)
            .map(|dc_state| dc_state.classification.state)
            .ok_or_else(|| SquarebitNativeOperatorError::InvalidPacket {
                parameter: "compact-classification".to_owned(),
                reason: format!("missing state {}", state.label()),
            })
    }
}

fn apply_vector_classifier(
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    scenario: &ScenarioModel,
    instance: &NativeCircuitInstance,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<()> {
    let input = classified_vector_state(
        blueprint,
        scenario,
        read_vector_net(
            network,
            net_values,
            &instance_pin(network, instance, "in", PortDirection::Input)?.net,
        )?,
    )?;
    let output_pin = instance_pin(network, instance, "out", PortDirection::Output)?;
    net_values.insert(output_pin.net.clone(), CircuitSignalValue::Vector(input));
    Ok(())
}

fn apply_scalar_classifier(
    blueprint: &CandidateBlueprint,
    network: &NativeCircuitNetwork,
    scenario: &ScenarioModel,
    instance: &NativeCircuitInstance,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<()> {
    let input_pin = instance_pin(network, instance, "in", PortDirection::Input)?;
    let output_pin = instance_pin(network, instance, "out", PortDirection::Output)?;
    let output = if blueprint.observed_output_mode == ObservedOutputMode::ScalarCollapse {
        let state = read_vector_net(network, net_values, &input_pin.net)?;
        CircuitSignalValue::Scalar(scalar_collapse_classify(&scenario.scalar, state)?)
    } else if network.operator.declared_output_kind() == SignalKind::Scalar {
        match read_net_value(network, net_values, &input_pin.net)? {
            CircuitSignalValue::Vector(state) => CircuitSignalValue::Scalar(
                classified_vector_state(blueprint, scenario, *state)? == SquaresistorState::S00,
            ),
            CircuitSignalValue::Scalar(bit) => CircuitSignalValue::Scalar(*bit),
        }
    } else {
        let state = classified_vector_state(
            blueprint,
            scenario,
            read_vector_net(network, net_values, &input_pin.net)?,
        )?;
        let output_axis = if output_pin.net.ends_with("-x") {
            state.bits().0
        } else if output_pin.net.ends_with("-y") {
            state.bits().1
        } else {
            return Err(invalid_network_error(
                network,
                format!(
                    "scalar classifier {} must drive an axis-tagged scalar net",
                    instance.name
                ),
            ));
        };
        CircuitSignalValue::Scalar(output_axis)
    };
    if signal_value_kind(output) != output_pin.signal_kind {
        return Err(invalid_network_error(
            network,
            format!(
                "scalar classifier {} output kind {} does not match net kind {}",
                instance.name,
                signal_value_kind(output).label(),
                output_pin.signal_kind.label()
            ),
        ));
    }
    net_values.insert(output_pin.net.clone(), output);
    Ok(())
}

fn apply_boundary_pack(
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &mut BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<()> {
    let x = read_scalar_net(
        network,
        net_values,
        &instance_pin(network, instance, "x", PortDirection::Input)?.net,
    )?;
    let y = read_scalar_net(
        network,
        net_values,
        &instance_pin(network, instance, "y", PortDirection::Input)?.net,
    )?;
    let output_pin = instance_pin(network, instance, "vout", PortDirection::Output)?;
    net_values.insert(
        output_pin.net.clone(),
        CircuitSignalValue::Vector(SquaresistorState::from_bits(x, y)),
    );
    Ok(())
}

fn logic_core_input(
    operator: SquarebitNativeOperator,
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<NativeOperatorInput> {
    match operator_profile(operator).family {
        OperatorFamily::Unary => Ok(NativeOperatorInput::Unary {
            input: logic_core_vector_input(network, instance, net_values, "a")?,
        }),
        OperatorFamily::Binary | OperatorFamily::Compare => Ok(NativeOperatorInput::Binary {
            left: logic_core_vector_input(network, instance, net_values, "a")?,
            right: logic_core_vector_input(network, instance, net_values, "b")?,
        }),
        OperatorFamily::Mux => Ok(NativeOperatorInput::Mux {
            when_zero: logic_core_vector_input(network, instance, net_values, "d0")?,
            when_one: logic_core_vector_input(network, instance, net_values, "d1")?,
            select: logic_core_scalar_input(network, instance, net_values, "sel")?,
        }),
    }
}

fn logic_core_vector_input(
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &BTreeMap<String, CircuitSignalValue>,
    port_name: &str,
) -> NativeResult<SquaresistorState> {
    if let Some(pin) = instance
        .pins
        .iter()
        .find(|pin| pin.direction == PortDirection::Input && pin.name == port_name)
    {
        if pin.signal_kind != SignalKind::Vector {
            return Err(invalid_network_error(
                network,
                format!(
                    "logic-core pin {port_name} must remain vector-valued, found {}",
                    pin.signal_kind.label()
                ),
            ));
        }
        read_vector_net(network, net_values, &pin.net)
    } else {
        let x_name = format!("{port_name}.x");
        let y_name = format!("{port_name}.y");
        let x = read_scalar_net(
            network,
            net_values,
            &instance_pin(network, instance, &x_name, PortDirection::Input)?.net,
        )?;
        let y = read_scalar_net(
            network,
            net_values,
            &instance_pin(network, instance, &y_name, PortDirection::Input)?.net,
        )?;
        Ok(SquaresistorState::from_bits(x, y))
    }
}

fn logic_core_scalar_input(
    network: &NativeCircuitNetwork,
    instance: &NativeCircuitInstance,
    net_values: &BTreeMap<String, CircuitSignalValue>,
    port_name: &str,
) -> NativeResult<bool> {
    let pin = instance_pin(network, instance, port_name, PortDirection::Input)?;
    if pin.signal_kind != SignalKind::Scalar {
        return Err(invalid_network_error(
            network,
            format!(
                "logic-core pin {port_name} must remain scalar-valued, found {}",
                pin.signal_kind.label()
            ),
        ));
    }
    read_scalar_net(network, net_values, &pin.net)
}

fn logic_core_output(
    operator: SquarebitNativeOperator,
    input: NativeOperatorInput,
) -> NativeResult<CircuitSignalValue> {
    if operator == SquarebitNativeOperator::CmpXy {
        Ok(CircuitSignalValue::Vector(compare_mismatch_state(input)?))
    } else {
        match simulate_declared_contract_output(operator, input)? {
            NativeOperatorOutput::Vector(state) => Ok(CircuitSignalValue::Vector(state)),
            NativeOperatorOutput::Scalar(bit) => Ok(CircuitSignalValue::Scalar(bit)),
        }
    }
}

fn read_output_port_value(
    network: &NativeCircuitNetwork,
    net_values: &BTreeMap<String, CircuitSignalValue>,
) -> NativeResult<NativeOperatorOutput> {
    let mut outputs = network
        .ports
        .iter()
        .filter(|port| port.direction == PortDirection::Output);
    let output = outputs.next().ok_or_else(|| {
        invalid_network_error(network, "circuit must expose one output port".to_owned())
    })?;
    if outputs.next().is_some() {
        return Err(invalid_network_error(
            network,
            "circuit must expose exactly one output port".to_owned(),
        ));
    }
    match (
        output.signal_kind,
        read_net_value(network, net_values, &output.net)?,
    ) {
        (SignalKind::Vector, CircuitSignalValue::Vector(state)) => {
            Ok(NativeOperatorOutput::Vector(*state))
        }
        (SignalKind::Scalar, CircuitSignalValue::Scalar(bit)) => {
            Ok(NativeOperatorOutput::Scalar(*bit))
        }
        (expected, actual) => Err(invalid_network_error(
            network,
            format!(
                "output port {} expects {} but net {} resolved to {}",
                output.name,
                expected.label(),
                output.net,
                signal_value_kind(*actual).label()
            ),
        )),
    }
}

fn find_port<'a>(
    network: &'a NativeCircuitNetwork,
    name: &str,
    direction: PortDirection,
) -> NativeResult<&'a NativeCircuitPort> {
    network
        .ports
        .iter()
        .find(|port| port.name == name && port.direction == direction)
        .ok_or_else(|| {
            invalid_network_error(
                network,
                format!("missing {} port {name}", direction.label()),
            )
        })
}

fn instance_pin<'a>(
    network: &NativeCircuitNetwork,
    instance: &'a NativeCircuitInstance,
    name: &str,
    direction: PortDirection,
) -> NativeResult<&'a NativeCircuitPin> {
    instance
        .pins
        .iter()
        .find(|pin| pin.name == name && pin.direction == direction)
        .ok_or_else(|| {
            invalid_network_error(
                network,
                format!(
                    "instance {} is missing {} pin {name}",
                    instance.name,
                    direction.label()
                ),
            )
        })
}

fn read_net_value<'a>(
    network: &NativeCircuitNetwork,
    net_values: &'a BTreeMap<String, CircuitSignalValue>,
    net_name: &str,
) -> NativeResult<&'a CircuitSignalValue> {
    net_values.get(net_name).ok_or_else(|| {
        invalid_network_error(
            network,
            format!("net {net_name} was read before it was driven"),
        )
    })
}

fn read_vector_net(
    network: &NativeCircuitNetwork,
    net_values: &BTreeMap<String, CircuitSignalValue>,
    net_name: &str,
) -> NativeResult<SquaresistorState> {
    match read_net_value(network, net_values, net_name)? {
        CircuitSignalValue::Vector(state) => Ok(*state),
        CircuitSignalValue::Scalar(_) => Err(invalid_network_error(
            network,
            format!("net {net_name} must carry a vector value"),
        )),
    }
}

fn read_scalar_net(
    network: &NativeCircuitNetwork,
    net_values: &BTreeMap<String, CircuitSignalValue>,
    net_name: &str,
) -> NativeResult<bool> {
    match read_net_value(network, net_values, net_name)? {
        CircuitSignalValue::Scalar(bit) => Ok(*bit),
        CircuitSignalValue::Vector(_) => Err(invalid_network_error(
            network,
            format!("net {net_name} must carry a scalar value"),
        )),
    }
}

fn signal_value_kind(value: CircuitSignalValue) -> SignalKind {
    match value {
        CircuitSignalValue::Vector(_) => SignalKind::Vector,
        CircuitSignalValue::Scalar(_) => SignalKind::Scalar,
    }
}

fn simulate_declared_contract_output(
    operator: SquarebitNativeOperator,
    input: NativeOperatorInput,
) -> NativeResult<NativeOperatorOutput> {
    match (operator, input) {
        (
            SquarebitNativeOperator::BufXy | SquarebitNativeOperator::Swap,
            NativeOperatorInput::Unary { input },
        ) => Ok(NativeOperatorOutput::Vector(match operator {
            SquarebitNativeOperator::BufXy => input,
            SquarebitNativeOperator::Swap => input.swapped(),
            _ => unreachable!("guarded by the match arm"),
        })),
        (SquarebitNativeOperator::NotXy, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                !x, !y,
            )))
        }
        (SquarebitNativeOperator::FlipX, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                !x, y,
            )))
        }
        (SquarebitNativeOperator::FlipY, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                x, !y,
            )))
        }
        (SquarebitNativeOperator::RotR, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                y, !x,
            )))
        }
        (SquarebitNativeOperator::RotL, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                !y, x,
            )))
        }
        (SquarebitNativeOperator::CflipXFromY, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                x ^ y,
                y,
            )))
        }
        (SquarebitNativeOperator::CflipYFromX, NativeOperatorInput::Unary { input }) => {
            let (x, y) = input.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                x,
                y ^ x,
            )))
        }
        (SquarebitNativeOperator::AndXy, NativeOperatorInput::Binary { left, right }) => {
            let (left_x, left_y) = left.bits();
            let (right_x, right_y) = right.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                left_x & right_x,
                left_y & right_y,
            )))
        }
        (SquarebitNativeOperator::OrXy, NativeOperatorInput::Binary { left, right }) => {
            let (left_x, left_y) = left.bits();
            let (right_x, right_y) = right.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                left_x | right_x,
                left_y | right_y,
            )))
        }
        (SquarebitNativeOperator::XorXy, NativeOperatorInput::Binary { left, right }) => {
            let (left_x, left_y) = left.bits();
            let (right_x, right_y) = right.bits();
            Ok(NativeOperatorOutput::Vector(SquaresistorState::from_bits(
                left_x ^ right_x,
                left_y ^ right_y,
            )))
        }
        (SquarebitNativeOperator::CmpXy, NativeOperatorInput::Binary { left, right }) => {
            Ok(NativeOperatorOutput::Scalar(left == right))
        }
        (
            SquarebitNativeOperator::MuxXy,
            NativeOperatorInput::Mux {
                when_zero,
                when_one,
                select,
            },
        ) => Ok(NativeOperatorOutput::Vector(if select {
            when_one
        } else {
            when_zero
        })),
        _ => Err(SquarebitNativeOperatorError::InvalidOperatorInput {
            operator: operator.label(),
            reason: format!("expected {}", operator_input_shape(operator)),
        }),
    }
}

fn scalar_collapse_classify(
    sweep: &SquaresistorScalarCollapseSweep,
    state: SquaresistorState,
) -> NativeResult<bool> {
    let mut currents = sweep
        .source
        .dc
        .states
        .iter()
        .map(|dc_state| dc_state.scalar_current.amperes())
        .collect::<Vec<_>>();
    currents.sort_by(f64::total_cmp);
    let threshold = f64::midpoint(currents[1], currents[2]);
    Ok(state_scalar_current(&sweep.source, state)? > threshold)
}

fn state_scalar_current(
    sweep: &SquaresistorVectorSweep,
    state: SquaresistorState,
) -> NativeResult<f64> {
    sweep
        .dc
        .states
        .iter()
        .find(|current| current.state == state)
        .map(|current| current.scalar_current.amperes())
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidPacket {
            parameter: "scalar-collapse-source".to_owned(),
            reason: format!("missing state {}", state.label()),
        })
}

#[derive(Clone, Copy, Debug)]
enum CompactAxis {
    X,
    Y,
}

#[derive(Clone, Copy, Debug)]
struct CompactArcSource {
    transition: SquaresistorTransition,
    axis: CompactAxis,
}

#[derive(Clone, Debug, Default)]
struct OutputAxisSources {
    x: Vec<CompactArcSource>,
    y: Vec<CompactArcSource>,
}

fn trace_axis_sources(
    operator: SquarebitNativeOperator,
    transition: &NativeOperatorInputTransition,
) -> NativeResult<OutputAxisSources> {
    let mut sources = OutputAxisSources::default();
    match operator {
        SquarebitNativeOperator::BufXy
        | SquarebitNativeOperator::NotXy
        | SquarebitNativeOperator::FlipX
        | SquarebitNativeOperator::FlipY
        | SquarebitNativeOperator::Swap
        | SquarebitNativeOperator::RotR
        | SquarebitNativeOperator::RotL
        | SquarebitNativeOperator::CflipXFromY
        | SquarebitNativeOperator::CflipYFromX => {
            if let (
                NativeOperatorInput::Unary { input: from },
                NativeOperatorInput::Unary { input: to },
            ) = (transition.from, transition.to)
            {
                let source = SquaresistorTransition::new(from, to)?;
                let x_changes = source.x_changes();
                let y_changes = source.y_changes();
                match operator {
                    SquarebitNativeOperator::BufXy
                    | SquarebitNativeOperator::NotXy
                    | SquarebitNativeOperator::FlipX
                    | SquarebitNativeOperator::FlipY => {
                        if x_changes {
                            sources.x.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::X,
                            });
                        }
                        if y_changes {
                            sources.y.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::Y,
                            });
                        }
                    }
                    SquarebitNativeOperator::Swap
                    | SquarebitNativeOperator::RotR
                    | SquarebitNativeOperator::RotL => {
                        if y_changes {
                            sources.x.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::Y,
                            });
                        }
                        if x_changes {
                            sources.y.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::X,
                            });
                        }
                    }
                    SquarebitNativeOperator::CflipXFromY => {
                        if x_changes {
                            sources.x.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::X,
                            });
                        }
                        if y_changes {
                            sources.x.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::Y,
                            });
                            sources.y.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::Y,
                            });
                        }
                    }
                    SquarebitNativeOperator::CflipYFromX => {
                        if x_changes {
                            sources.x.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::X,
                            });
                            sources.y.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::X,
                            });
                        }
                        if y_changes {
                            sources.y.push(CompactArcSource {
                                transition: source,
                                axis: CompactAxis::Y,
                            });
                        }
                    }
                    _ => unreachable!("guarded by outer match"),
                }
            } else {
                return Err(SquarebitNativeOperatorError::InvalidOperatorInput {
                    operator: operator.label(),
                    reason: "expected one unary vector input".to_owned(),
                });
            }
        }
        SquarebitNativeOperator::AndXy
        | SquarebitNativeOperator::OrXy
        | SquarebitNativeOperator::XorXy
        | SquarebitNativeOperator::CmpXy => {
            if let (
                NativeOperatorInput::Binary {
                    left: from_left,
                    right: from_right,
                },
                NativeOperatorInput::Binary {
                    left: to_left,
                    right: to_right,
                },
            ) = (transition.from, transition.to)
            {
                append_binary_axis_sources(&mut sources, from_left, to_left)?;
                append_binary_axis_sources(&mut sources, from_right, to_right)?;
            } else {
                return Err(SquarebitNativeOperatorError::InvalidOperatorInput {
                    operator: operator.label(),
                    reason: "expected two vector inputs".to_owned(),
                });
            }
        }
        SquarebitNativeOperator::MuxXy => {
            if let (
                NativeOperatorInput::Mux {
                    when_zero: from_zero,
                    when_one: from_one,
                    select: from_select,
                },
                NativeOperatorInput::Mux {
                    when_zero: to_zero,
                    when_one: to_one,
                    select: to_select,
                },
            ) = (transition.from, transition.to)
            {
                let from_selected = if from_select { from_one } else { from_zero };
                let to_selected = if to_select { to_one } else { to_zero };
                let source = SquaresistorTransition::new(from_selected, to_selected)?;
                if source.x_changes() {
                    sources.x.push(CompactArcSource {
                        transition: source,
                        axis: CompactAxis::X,
                    });
                }
                if source.y_changes() {
                    sources.y.push(CompactArcSource {
                        transition: source,
                        axis: CompactAxis::Y,
                    });
                }
            } else {
                return Err(SquarebitNativeOperatorError::InvalidOperatorInput {
                    operator: operator.label(),
                    reason: "expected two vector inputs plus one scalar select".to_owned(),
                });
            }
        }
    }
    if sources.x.is_empty() && sources.y.is_empty() {
        Err(SquarebitNativeOperatorError::InvalidTransitionLedger {
            operator: operator.label(),
            reason: "cannot derive compact timing arcs from the changed input pins".to_owned(),
        })
    } else {
        Ok(sources)
    }
}

fn append_binary_axis_sources(
    sources: &mut OutputAxisSources,
    from: SquaresistorState,
    to: SquaresistorState,
) -> NativeResult<()> {
    if from == to {
        return Ok(());
    }
    let source = SquaresistorTransition::new(from, to)?;
    if source.x_changes() {
        sources.x.push(CompactArcSource {
            transition: source,
            axis: CompactAxis::X,
        });
    }
    if source.y_changes() {
        sources.y.push(CompactArcSource {
            transition: source,
            axis: CompactAxis::Y,
        });
    }
    Ok(())
}

fn mapped_axis_delay(
    sweep: &SquaresistorVectorSweep,
    operator: SquarebitNativeOperator,
    sources: &[CompactArcSource],
    output_axis: &'static str,
) -> NativeResult<Option<Time>> {
    let mut max_delay: Option<Time> = None;
    for source in sources {
        let compact_delay = match source.axis {
            CompactAxis::X => lookup_transition(sweep, source.transition)?
                .delay_x
                .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
                    operator: operator.label(),
                    reason: format!(
                        "compact source transition {} is missing an x-axis delay for output axis {output_axis}",
                        source.transition.label()
                    ),
                })?,
            CompactAxis::Y => lookup_transition(sweep, source.transition)?
                .delay_y
                .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
                    operator: operator.label(),
                    reason: format!(
                        "compact source transition {} is missing a y-axis delay for output axis {output_axis}",
                        source.transition.label()
                    ),
                })?,
        };
        max_delay = Some(match max_delay {
            Some(current) if current.seconds() >= compact_delay.seconds() => current,
            _ => compact_delay,
        });
    }
    Ok(max_delay)
}

fn select_dominant_source_transition(
    sweep: &SquaresistorVectorSweep,
    operator: SquarebitNativeOperator,
    sources: &OutputAxisSources,
) -> NativeResult<SquaresistorTransition> {
    let mut dominant: Option<(SquaresistorTransition, Time)> = None;
    for source in sources.x.iter().chain(&sources.y) {
        let delay = match source.axis {
            CompactAxis::X => lookup_transition(sweep, source.transition)?
                .delay_x
                .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
                    operator: operator.label(),
                    reason: format!(
                        "compact source transition {} is missing an x-axis delay",
                        source.transition.label()
                    ),
                })?,
            CompactAxis::Y => lookup_transition(sweep, source.transition)?
                .delay_y
                .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
                    operator: operator.label(),
                    reason: format!(
                        "compact source transition {} is missing a y-axis delay",
                        source.transition.label()
                    ),
                })?,
        };
        let replace = match dominant {
            Some((_, current)) => delay.seconds() > current.seconds(),
            None => true,
        };
        if replace {
            dominant = Some((source.transition, delay));
        }
    }
    dominant.map(|(transition, _)| transition).ok_or_else(|| {
        SquarebitNativeOperatorError::InvalidTransitionLedger {
            operator: operator.label(),
            reason: "no compact source transition is available for the changed inputs".to_owned(),
        }
    })
}

fn compare_mismatch_state(input: NativeOperatorInput) -> NativeResult<SquaresistorState> {
    if let NativeOperatorInput::Binary { left, right } = input {
        let (left_x, left_y) = left.bits();
        let (right_x, right_y) = right.bits();
        Ok(SquaresistorState::from_bits(
            left_x ^ right_x,
            left_y ^ right_y,
        ))
    } else {
        Err(SquarebitNativeOperatorError::InvalidOperatorInput {
            operator: SquarebitNativeOperator::CmpXy.label(),
            reason: "compare requires a binary input".to_owned(),
        })
    }
}

fn lookup_transition(
    sweep: &SquaresistorVectorSweep,
    transition: SquaresistorTransition,
) -> NativeResult<&crate::TransitionResult> {
    sweep
        .transitions
        .iter()
        .find(|current| current.transition == transition)
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
            operator: "compact-sweep",
            reason: format!("missing source transition {}", transition.label()),
        })
}

fn enumerate_inputs(operator: SquarebitNativeOperator) -> Vec<NativeOperatorInput> {
    match operator_profile(operator).family {
        OperatorFamily::Unary => SquaresistorState::ALL
            .into_iter()
            .map(|input| NativeOperatorInput::Unary { input })
            .collect(),
        OperatorFamily::Binary | OperatorFamily::Compare => SquaresistorState::ALL
            .into_iter()
            .flat_map(|left| {
                SquaresistorState::ALL
                    .into_iter()
                    .map(move |right| NativeOperatorInput::Binary { left, right })
            })
            .collect(),
        OperatorFamily::Mux => [false, true]
            .into_iter()
            .flat_map(|select| {
                SquaresistorState::ALL
                    .into_iter()
                    .flat_map(move |when_zero| {
                        SquaresistorState::ALL.into_iter().map(move |when_one| {
                            NativeOperatorInput::Mux {
                                when_zero,
                                when_one,
                                select,
                            }
                        })
                    })
            })
            .collect(),
    }
}

fn validate_truth_table(
    operator: SquarebitNativeOperator,
    truth_table: &[NativeOperatorTruthTableEntry],
) -> NativeResult<()> {
    let expected_domain = enumerate_inputs(operator);
    if truth_table.len() != expected_domain.len() {
        return Err(SquarebitNativeOperatorError::InvalidTruthTable {
            operator: operator.label(),
            reason: format!(
                "expected {} rows but found {}",
                expected_domain.len(),
                truth_table.len()
            ),
        });
    }
    let mut seen = BTreeSet::new();
    for entry in truth_table {
        if !seen.insert(entry.input) {
            return Err(SquarebitNativeOperatorError::InvalidTruthTable {
                operator: operator.label(),
                reason: format!("duplicate input {}", entry.input.label()),
            });
        }
        if operator.evaluate(&entry.input)? != entry.output {
            return Err(SquarebitNativeOperatorError::InvalidTruthTable {
                operator: operator.label(),
                reason: format!("mismatched output for {}", entry.input.label()),
            });
        }
    }
    Ok(())
}

fn enumerate_transitions_from_truth_table(
    operator: SquarebitNativeOperator,
    truth_table: &[NativeOperatorTruthTableEntry],
) -> NativeResult<Vec<NativeOperatorInputTransition>> {
    validate_truth_table(operator, truth_table)?;
    let mut transitions = Vec::new();
    for from in truth_table {
        for to in truth_table {
            if from.input != to.input && from.output != to.output {
                transitions.push(NativeOperatorInputTransition {
                    from: from.input,
                    to: to.input,
                    expected_output_from: from.output,
                    expected_output_to: to.output,
                });
            }
        }
    }
    Ok(transitions)
}

fn validate_input_transitions(
    operator: SquarebitNativeOperator,
    transitions: &[NativeOperatorInputTransition],
    truth_table: &[NativeOperatorTruthTableEntry],
) -> NativeResult<()> {
    let expected = enumerate_transitions_from_truth_table(operator, truth_table)?;
    if transitions.len() != expected.len() {
        return Err(SquarebitNativeOperatorError::InvalidTransitionLedger {
            operator: operator.label(),
            reason: format!(
                "expected {} transitions but found {}",
                expected.len(),
                transitions.len()
            ),
        });
    }
    let mut seen = BTreeSet::new();
    for transition in transitions {
        let key = format!("{}=>{}", transition.from.label(), transition.to.label());
        if !seen.insert(key.clone()) {
            return Err(SquarebitNativeOperatorError::InvalidTransitionLedger {
                operator: operator.label(),
                reason: format!("duplicate transition {key}"),
            });
        }
        let expected_from = operator.evaluate(&transition.from)?;
        let expected_to = operator.evaluate(&transition.to)?;
        if expected_from != transition.expected_output_from
            || expected_to != transition.expected_output_to
        {
            return Err(SquarebitNativeOperatorError::InvalidTransitionLedger {
                operator: operator.label(),
                reason: format!("mismatched outputs for transition {key}"),
            });
        }
        if transition.expected_output_from == transition.expected_output_to {
            return Err(SquarebitNativeOperatorError::InvalidTransitionLedger {
                operator: operator.label(),
                reason: format!("transition {key} does not affect the declared output"),
            });
        }
    }
    Ok(())
}

fn max_reported_time(
    values: impl IntoIterator<Item = Time>,
    operator: SquarebitNativeOperator,
    candidate: OperatorImplementationKind,
    metric: &'static str,
) -> NativeResult<Time> {
    values
        .into_iter()
        .max_by(|left, right| left.seconds().total_cmp(&right.seconds()))
        .ok_or_else(|| SquarebitNativeOperatorError::InvalidTransitionLedger {
            operator: operator.label(),
            reason: format!("{candidate:?} produced no {metric} observations"),
        })
}

fn build_transition_note(
    source_control: SquaresistorControlMode,
    transition: SquaresistorTransition,
) -> String {
    format!(
        "timing arc derived from compact transition {} under {}",
        transition.label(),
        source_control.label()
    )
}

fn scale_compact_packet(
    packet: &SquaresistorParameterPacket,
    factors: ScenarioFactors,
) -> NativeResult<SquaresistorParameterPacket> {
    let mut scaled = packet.clone();
    scaled.static_coupling.gate_x_from_y =
        Ratio::try_from(packet.static_coupling.gate_x_from_y.value() * factors.coupling)?;
    scaled.static_coupling.gate_y_from_x =
        Ratio::try_from(packet.static_coupling.gate_y_from_x.value() * factors.coupling)?;
    scaled.static_coupling.body_to_x =
        Ratio::try_from(packet.static_coupling.body_to_x.value() * factors.coupling)?;
    scaled.static_coupling.body_to_y =
        Ratio::try_from(packet.static_coupling.body_to_y.value() * factors.coupling)?;
    scaled.capacitive_coupling.c_xy =
        Capacitance::try_from(packet.capacitive_coupling.c_xy.farads() * factors.coupling)?;
    scaled.capacitive_coupling.c_yx =
        Capacitance::try_from(packet.capacitive_coupling.c_yx.farads() * factors.coupling)?;
    scaled.shared_source.resistance =
        Resistance::try_from(packet.shared_source.resistance.ohms() * factors.coupling)?;
    scaled.shared_source.capacitance =
        Capacitance::try_from(packet.shared_source.capacitance.farads() * factors.coupling)?;
    scaled.thermal_coupling.resistance = KelvinPerWatt::try_from(
        packet.thermal_coupling.resistance.kelvin_per_watt() * factors.coupling,
    )?;
    scaled.loads.drain_x_load_capacitance =
        Capacitance::try_from(packet.loads.drain_x_load_capacitance.farads() * factors.load)?;
    scaled.loads.drain_y_load_capacitance =
        Capacitance::try_from(packet.loads.drain_y_load_capacitance.farads() * factors.load)?;
    scaled.channel_x.drive_coefficient = AlphaPowerDriveCoefficient::try_from(
        packet.channel_x.drive_coefficient.amperes_per_volt_alpha() * factors.drive,
    )?;
    scaled.channel_y.drive_coefficient = AlphaPowerDriveCoefficient::try_from(
        packet.channel_y.drive_coefficient.amperes_per_volt_alpha() * factors.drive,
    )?;
    Ok(scaled)
}

fn validate_native_packet(packet: &SquarebitNativeOperatorPacket) -> NativeResult<()> {
    if packet.profile_id.trim().is_empty() {
        return Err(invalid_packet("profile_id", "must be nonempty"));
    }
    if packet.profile_summary.trim().is_empty() {
        return Err(invalid_packet("profile_summary", "must be nonempty"));
    }
    if packet.provenance_note.trim().is_empty() {
        return Err(invalid_packet("provenance_note", "must be nonempty"));
    }
    if packet.compact_packet.profile_id.trim().is_empty() {
        return Err(invalid_packet(
            "compact_packet.profile_id",
            "must be nonempty",
        ));
    }
    ensure_native_positive(
        "coefficients.vector_device_area",
        packet.coefficients.vector_device_area.square_meters(),
    )?;
    ensure_native_positive(
        "coefficients.scalar_transistor_area",
        packet.coefficients.scalar_transistor_area.square_meters(),
    )?;
    ensure_native_positive(
        "coefficients.vector_classifier_area",
        packet.coefficients.vector_classifier_area.square_meters(),
    )?;
    ensure_native_positive(
        "coefficients.route_segment_area",
        packet.coefficients.route_segment_area.square_meters(),
    )?;
    ensure_native_positive(
        "coefficients.local_route_length",
        packet.coefficients.local_route_length.meters(),
    )?;
    ensure_native_positive(
        "coefficients.cross_route_length",
        packet.coefficients.cross_route_length.meters(),
    )?;
    ensure_native_positive(
        "coefficients.output_load_limit",
        packet.coefficients.output_load_limit.farads(),
    )?;
    for (name, value) in [
        (
            "coefficients.route_segment_energy",
            packet.coefficients.route_segment_energy.joules(),
        ),
        (
            "coefficients.route_buffer_energy",
            packet.coefficients.route_buffer_energy.joules(),
        ),
        (
            "coefficients.vector_classifier_energy",
            packet.coefficients.vector_classifier_energy.joules(),
        ),
        (
            "coefficients.scalar_classifier_energy",
            packet.coefficients.scalar_classifier_energy.joules(),
        ),
        (
            "coefficients.scalar_transistor_switch_energy",
            packet.coefficients.scalar_transistor_switch_energy.joules(),
        ),
        (
            "coefficients.select_path_energy",
            packet.coefficients.select_path_energy.joules(),
        ),
        (
            "coefficients.vector_classifier_leakage_power",
            packet.coefficients.vector_classifier_leakage_power.watts(),
        ),
        (
            "coefficients.vector_leakage_power",
            packet.coefficients.vector_leakage_power.watts(),
        ),
        (
            "coefficients.scalar_leakage_power",
            packet.coefficients.scalar_leakage_power.watts(),
        ),
        (
            "coefficients.route_leakage_power",
            packet.coefficients.route_leakage_power.watts(),
        ),
        (
            "coefficients.select_input_capacitance",
            packet.coefficients.select_input_capacitance.farads(),
        ),
        (
            "coefficients.route_segment_delay",
            packet.coefficients.route_segment_delay.seconds(),
        ),
        (
            "coefficients.route_crossing_delay",
            packet.coefficients.route_crossing_delay.seconds(),
        ),
        (
            "coefficients.route_buffer_delay",
            packet.coefficients.route_buffer_delay.seconds(),
        ),
        (
            "coefficients.load_delay_coefficient",
            packet.coefficients.load_delay_coefficient.seconds(),
        ),
        (
            "coefficients.select_path_delay",
            packet.coefficients.select_path_delay.seconds(),
        ),
        (
            "coefficients.vector_classifier_delay",
            packet.coefficients.vector_classifier_delay.seconds(),
        ),
        (
            "coefficients.scalar_classifier_delay",
            packet.coefficients.scalar_classifier_delay.seconds(),
        ),
        (
            "coefficients.output_vector_slew",
            packet.coefficients.output_vector_slew.seconds(),
        ),
        (
            "coefficients.output_scalar_slew",
            packet.coefficients.output_scalar_slew.seconds(),
        ),
        (
            "coefficients.internal_slew",
            packet.coefficients.internal_slew.seconds(),
        ),
    ] {
        ensure_native_nonnegative(name, value)?;
    }
    for (name, credit) in [
        (
            "coefficients.vector_area_sharing_credit",
            packet.coefficients.vector_area_sharing_credit.value(),
        ),
        (
            "coefficients.packed_area_sharing_credit",
            packet.coefficients.packed_area_sharing_credit.value(),
        ),
        (
            "coefficients.factored_area_sharing_credit",
            packet.coefficients.factored_area_sharing_credit.value(),
        ),
    ] {
        ensure_native_nonnegative(name, credit)?;
        if credit >= 1.0 {
            return Err(invalid_packet(name, "must be less than one"));
        }
    }
    for (name, value) in [
        (
            "coefficients.route_coupling_disturbance",
            packet.coefficients.route_coupling_disturbance.value(),
        ),
        (
            "coefficients.route_coupling_delay_penalty",
            packet.coefficients.route_coupling_delay_penalty.value(),
        ),
        (
            "coefficients.drive_delay_sensitivity",
            packet.coefficients.drive_delay_sensitivity.value(),
        ),
        (
            "coefficients.drive_area_sensitivity",
            packet.coefficients.drive_area_sensitivity.value(),
        ),
    ] {
        ensure_native_nonnegative(name, value)?;
    }
    Ok(())
}

fn validate_positive_scale(label: &'static str, value: f64) -> NativeResult<()> {
    ensure_native_positive(label, value)
}

fn option_time(value: Option<Time>) -> String {
    value.map_or_else(|| "na".to_owned(), |current| format_real(current.seconds()))
}

fn option_ratio(value: Option<Ratio>) -> String {
    value.map_or_else(|| "na".to_owned(), |current| format_real(current.value()))
}

fn option_capacitance(value: Option<Capacitance>) -> String {
    value.map_or_else(|| "na".to_owned(), |current| format_real(current.farads()))
}

fn join_candidate_labels(candidates: &[OperatorImplementationKind]) -> String {
    if candidates.is_empty() {
        "none".to_owned()
    } else {
        candidates
            .iter()
            .map(|candidate| candidate.label())
            .collect::<Vec<_>>()
            .join(",")
    }
}

fn operator_input_shape(operator: SquarebitNativeOperator) -> &'static str {
    match operator_profile(operator).family {
        OperatorFamily::Unary => "one unary vector input",
        OperatorFamily::Binary | OperatorFamily::Compare => "two vector inputs",
        OperatorFamily::Mux => "two vector inputs plus one scalar select",
    }
}

fn invalid_packet(
    parameter: impl Into<String>,
    reason: impl Into<String>,
) -> SquarebitNativeOperatorError {
    SquarebitNativeOperatorError::InvalidPacket {
        parameter: parameter.into(),
        reason: reason.into(),
    }
}

fn invalid_network_error(
    network: &NativeCircuitNetwork,
    reason: impl Into<String>,
) -> SquarebitNativeOperatorError {
    SquarebitNativeOperatorError::InvalidNetwork {
        operator: network.operator.label(),
        candidate: network.candidate.label(),
        reason: reason.into(),
    }
}

fn ensure_native_finite(quantity: &'static str, value: f64) -> NativeResult<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(SquarebitNativeOperatorError::InvalidUnit {
            quantity,
            value,
            expectation: "a finite IEEE-754 value",
        })
    }
}

fn ensure_native_nonnegative(quantity: &'static str, value: f64) -> NativeResult<()> {
    ensure_native_finite(quantity, value)?;
    if value < 0.0 {
        Err(SquarebitNativeOperatorError::InvalidUnit {
            quantity,
            value,
            expectation: "a nonnegative finite value",
        })
    } else {
        Ok(())
    }
}

fn ensure_native_positive(quantity: &'static str, value: f64) -> NativeResult<()> {
    ensure_native_finite(quantity, value)?;
    if value <= 0.0 {
        Err(SquarebitNativeOperatorError::InvalidUnit {
            quantity,
            value,
            expectation: "a strictly positive finite value",
        })
    } else {
        Ok(())
    }
}

fn encode_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('[', "\\[")
        .replace(']', "\\]")
}

fn format_real(value: f64) -> String {
    let normalized = if value == -0.0 { 0.0 } else { value };
    format!("{normalized:.12e}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_transition_ledger_fails_closed() {
        let operator = SquarebitNativeOperator::BufXy;
        let truth = enumerate_squarebit_native_truth_table(operator).expect("truth table");
        let mut transitions =
            enumerate_squarebit_native_input_transitions(operator).expect("transition ledger");
        transitions.push(transitions[0].clone());
        let error =
            validate_input_transitions(operator, &transitions, &truth).expect_err("must fail");
        assert!(matches!(
            error,
            SquarebitNativeOperatorError::InvalidTransitionLedger { .. }
        ));
    }

    #[test]
    fn invalid_network_fails_closed() {
        let packet = synthetic_squarebit_native_operator_packet();
        let blueprint = candidate_blueprint(
            SquarebitNativeOperator::BufXy,
            operator_profile(SquarebitNativeOperator::BufXy),
            OperatorImplementationKind::VectorSquaresistor,
        );
        let mut network = build_network(&packet, SquarebitNativeOperator::BufXy, &blueprint);
        network.routes[0].net = "missing-net".to_owned();
        let error = validate_network(
            SquarebitNativeOperator::BufXy,
            OperatorImplementationKind::VectorSquaresistor,
            &network,
        )
        .expect_err("must fail");
        assert!(matches!(
            error,
            SquarebitNativeOperatorError::InvalidNetwork { .. }
        ));
    }

    #[test]
    fn ratio_denominator_collapse_is_explicit() {
        let summary = NativeOperatorSummary {
            latency: Time::try_from(1.0).expect("valid"),
            clock_period: Time::try_from(1.0).expect("valid"),
            throughput_vectors_per_cycle: Ratio::try_from(1.0).expect("valid"),
            issue_interval_cycles: Ratio::try_from(1.0).expect("valid"),
            area: Area::zero(),
            dynamic_energy: Energy::try_from(1.0).expect("valid"),
            leakage_energy: Energy::try_from(1.0).expect("valid"),
            total_energy: Energy::try_from(2.0).expect("valid"),
            input_capacitance: Vec::new(),
            output_load: OutputLoadProfile {
                x: None,
                y: None,
                scalar: None,
                limit: Capacitance::try_from(1.0).expect("valid"),
            },
            route: RouteEstimate {
                total_length: Length::zero(),
                total_area: Area::zero(),
                route_segments: 0,
                cross_route_segments: 0,
                route_buffers: 0,
                crossings: 0,
            },
            counts: ImplementationCounts {
                vector_devices: 0,
                conventional_transistors: 0,
                vector_classifiers: 0,
                scalar_classifiers: 0,
            },
            simultaneous_switching_penalty: Ratio::try_from(1.0).expect("valid"),
            max_cross_disturbance: Ratio::zero(),
            temporary_invalid_transitions: 0,
        };
        let error = compute_ratios(
            SquarebitNativeOperator::BufXy,
            OperatorImplementationKind::VectorSquaresistor,
            OperatorImplementationKind::ConventionalPacked,
            &summary,
            &summary,
        )
        .expect_err("must fail");
        assert!(matches!(
            error,
            SquarebitNativeOperatorError::InvalidRatioDenominator { metric: "area", .. }
        ));
    }

    #[test]
    fn declared_contract_model_matches_public_operator_semantics() {
        for operator in SquarebitNativeOperator::ALL {
            for input in enumerate_inputs(operator) {
                assert_eq!(
                    simulate_declared_contract_output(operator, input).expect("declared contract"),
                    operator.evaluate(&input).expect("public semantics"),
                    "{} {}",
                    operator.label(),
                    input.label()
                );
            }
        }
    }

    #[test]
    fn vector_logic_core_without_complementary_support_fails_closed() {
        let packet = synthetic_squarebit_native_operator_packet();
        let profile = operator_profile(SquarebitNativeOperator::BufXy);
        let blueprint = candidate_blueprint(
            SquarebitNativeOperator::BufXy,
            profile,
            OperatorImplementationKind::VectorSquaresistor,
        );
        let mut network = build_network(&packet, SquarebitNativeOperator::BufXy, &blueprint);
        let logic_core = network
            .instances
            .iter_mut()
            .find(|instance| instance.name == "logic-core")
            .expect("logic core");
        logic_core.conventional_transistors =
            required_vector_support_transistors(profile).saturating_sub(1);
        let error = validate_network(
            SquarebitNativeOperator::BufXy,
            OperatorImplementationKind::VectorSquaresistor,
            &network,
        )
        .expect_err("must fail");
        assert!(matches!(
            error,
            SquarebitNativeOperatorError::InvalidNetwork { .. }
        ));
    }

    #[test]
    fn observed_output_depends_on_candidate_network_routing() {
        let packet = synthetic_squarebit_native_operator_packet();
        let scenario = build_scenario_model(
            &packet,
            ScenarioFactors {
                coupling: 1.0,
                load: 1.0,
                route: 1.0,
                drive: 1.0,
            },
        )
        .expect("scenario");
        let blueprint = candidate_blueprint(
            SquarebitNativeOperator::AndXy,
            operator_profile(SquarebitNativeOperator::AndXy),
            OperatorImplementationKind::ConventionalFactored,
        );
        let mut network = build_network(&packet, SquarebitNativeOperator::AndXy, &blueprint);
        let input = NativeOperatorInput::Binary {
            left: SquaresistorState::S01,
            right: SquaresistorState::S11,
        };
        assert_eq!(
            observed_output(
                SquarebitNativeOperator::AndXy,
                &blueprint,
                &network,
                &scenario,
                input,
            )
            .expect("network-derived output"),
            NativeOperatorOutput::Vector(SquaresistorState::S01)
        );
        let logic_core = network
            .instances
            .iter_mut()
            .find(|instance| instance.name == "logic-core")
            .expect("logic core");
        logic_core
            .pins
            .iter_mut()
            .find(|pin| pin.name == "a.y")
            .expect("a.y pin")
            .net = "a-x".to_owned();
        assert_eq!(
            observed_output(
                SquarebitNativeOperator::AndXy,
                &blueprint,
                &network,
                &scenario,
                input,
            )
            .expect("miswired output"),
            NativeOperatorOutput::Vector(SquaresistorState::S00)
        );
    }

    #[test]
    fn vector_classifier_leakage_is_charged() {
        let packet = synthetic_squarebit_native_operator_packet();
        let scenario = build_scenario_model(
            &packet,
            ScenarioFactors {
                coupling: 1.0,
                load: 1.0,
                route: 1.0,
                drive: 1.0,
            },
        )
        .expect("scenario");
        let with_classifier = candidate_blueprint(
            SquarebitNativeOperator::BufXy,
            operator_profile(SquarebitNativeOperator::BufXy),
            OperatorImplementationKind::VectorSquaresistor,
        );
        let mut without_classifier = with_classifier.clone();
        without_classifier.vector_classifier_count = 0;
        let latency = Time::try_from(1.0e-9).expect("latency");
        let with_energy =
            leakage_energy(&packet, &with_classifier, &scenario, latency).expect("with leakage");
        let without_energy = leakage_energy(&packet, &without_classifier, &scenario, latency)
            .expect("without leakage");
        assert!(with_energy.joules() > without_energy.joules());
    }
}
