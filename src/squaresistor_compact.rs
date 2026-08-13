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

//! Synthetic coupled-device reference for the V1 Squaresistor contract.

use crate::DimBit;
use std::convert::TryFrom;
use std::error::Error;
use std::fmt;
use std::fmt::Write;

const THERMAL_VOLTAGE_PER_KELVIN: f64 = 8.617_333_262_145e-5;
const FLOAT_FLOOR: f64 = 1.0e-18;
const REPORT_SCHEMA: &str = "squarebit-squaresistor-compact-v1";

macro_rules! finite_unit {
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
            type Error = SquaresistorCompactError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_finite(stringify!($name), value)?;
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
            type Error = SquaresistorCompactError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_nonnegative(stringify!($name), value)?;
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
            type Error = SquaresistorCompactError;

            fn try_from(value: f64) -> Result<Self, Self::Error> {
                ensure_positive(stringify!($name), value)?;
                Ok(Self(value))
            }
        }
    };
}

finite_unit!(Voltage, volts, finite);
finite_unit!(Current, amperes, finite);
finite_unit!(Resistance, ohms, nonnegative);
finite_unit!(Capacitance, farads, nonnegative);
finite_unit!(Temperature, kelvin, positive);
finite_unit!(Time, seconds, finite);
finite_unit!(Energy, joules, nonnegative);
finite_unit!(Power, watts, nonnegative);
finite_unit!(Charge, coulombs, finite);
finite_unit!(Ratio, value, finite);
finite_unit!(InverseVoltage, per_volt, nonnegative);
finite_unit!(VoltagePerKelvin, volts_per_kelvin, finite);
finite_unit!(KelvinPerWatt, kelvin_per_watt, nonnegative);
finite_unit!(Transconductance, siemens, finite);
finite_unit!(
    AlphaPowerDriveCoefficient,
    amperes_per_volt_alpha,
    nonnegative
);

impl Energy {
    fn add_positive(self, delta: f64) -> Result<Self, SquaresistorCompactError> {
        let updated = self.joules() + delta.max(0.0);
        Self::try_from(updated)
    }
}

impl Current {
    #[must_use]
    pub fn abs(self) -> Self {
        Self(self.amperes().abs())
    }
}

impl Voltage {
    #[must_use]
    pub fn abs(self) -> Self {
        Self(self.volts().abs())
    }
}

/// Typed validation, convergence, or serialization failure.
#[derive(Clone, Debug)]
pub enum SquaresistorCompactError {
    InvalidUnit {
        quantity: &'static str,
        value: f64,
        expectation: &'static str,
    },
    InvalidParameter {
        parameter: String,
        reason: String,
    },
    InvalidCapacitanceMatrix {
        reason: String,
    },
    InvalidDirectSwing {
        label: &'static str,
        value: f64,
    },
    TransitionIdentity,
    NonConvergence {
        context: String,
        iterations: u32,
        residual: f64,
    },
}

impl fmt::Display for SquaresistorCompactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUnit {
                quantity,
                value,
                expectation,
            } => write!(
                formatter,
                "{quantity}={value} is invalid; expected {expectation}"
            ),
            Self::InvalidParameter { parameter, reason } => {
                write!(formatter, "{parameter} is invalid: {reason}")
            }
            Self::InvalidCapacitanceMatrix { reason } => {
                write!(formatter, "capacitance matrix is invalid: {reason}")
            }
            Self::InvalidDirectSwing { label, value } => {
                write!(
                    formatter,
                    "direct swing {label} is invalid for rho normalization: {value:.6e}"
                )
            }
            Self::TransitionIdentity => {
                write!(formatter, "Squaresistor transitions must change state")
            }
            Self::NonConvergence {
                context,
                iterations,
                residual,
            } => write!(
                formatter,
                "{context} did not converge in {iterations} iterations; residual={residual:.6e}"
            ),
        }
    }
}

impl Error for SquaresistorCompactError {}

/// The four V1 digital operating points.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum SquaresistorState {
    S00,
    S10,
    S01,
    S11,
}

impl SquaresistorState {
    pub const ALL: [Self; 4] = [Self::S00, Self::S10, Self::S01, Self::S11];

    #[must_use]
    pub const fn bits(self) -> (bool, bool) {
        match self {
            Self::S00 => (false, false),
            Self::S10 => (true, false),
            Self::S01 => (false, true),
            Self::S11 => (true, true),
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::S00 => "00",
            Self::S10 => "10",
            Self::S01 => "01",
            Self::S11 => "11",
        }
    }

    #[must_use]
    pub const fn swapped(self) -> Self {
        match self {
            Self::S00 => Self::S00,
            Self::S10 => Self::S01,
            Self::S01 => Self::S10,
            Self::S11 => Self::S11,
        }
    }

    #[must_use]
    pub fn dimbit(self) -> DimBit<2> {
        let value = match self {
            Self::S00 => 0,
            Self::S10 => 1,
            Self::S01 => 2,
            Self::S11 => 3,
        };
        DimBit::from_validated_value(value)
    }

    #[must_use]
    pub const fn from_bits(x: bool, y: bool) -> Self {
        match (x, y) {
            (false, false) => Self::S00,
            (true, false) => Self::S10,
            (false, true) => Self::S01,
            (true, true) => Self::S11,
        }
    }
}

/// One directed nonidentity digital transition.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub struct SquaresistorTransition {
    pub from: SquaresistorState,
    pub to: SquaresistorState,
}

impl SquaresistorTransition {
    pub const ALL_NONIDENTITY: [Self; 12] = [
        Self {
            from: SquaresistorState::S00,
            to: SquaresistorState::S10,
        },
        Self {
            from: SquaresistorState::S00,
            to: SquaresistorState::S01,
        },
        Self {
            from: SquaresistorState::S00,
            to: SquaresistorState::S11,
        },
        Self {
            from: SquaresistorState::S10,
            to: SquaresistorState::S00,
        },
        Self {
            from: SquaresistorState::S10,
            to: SquaresistorState::S01,
        },
        Self {
            from: SquaresistorState::S10,
            to: SquaresistorState::S11,
        },
        Self {
            from: SquaresistorState::S01,
            to: SquaresistorState::S00,
        },
        Self {
            from: SquaresistorState::S01,
            to: SquaresistorState::S10,
        },
        Self {
            from: SquaresistorState::S01,
            to: SquaresistorState::S11,
        },
        Self {
            from: SquaresistorState::S11,
            to: SquaresistorState::S00,
        },
        Self {
            from: SquaresistorState::S11,
            to: SquaresistorState::S10,
        },
        Self {
            from: SquaresistorState::S11,
            to: SquaresistorState::S01,
        },
    ];

    /// Constructs one directed nonidentity state transition.
    ///
    /// # Errors
    ///
    /// Returns an error when `from == to`.
    pub fn new(
        from: SquaresistorState,
        to: SquaresistorState,
    ) -> Result<Self, SquaresistorCompactError> {
        if from == to {
            return Err(SquaresistorCompactError::TransitionIdentity);
        }
        Ok(Self { from, to })
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match (self.from, self.to) {
            (SquaresistorState::S00, SquaresistorState::S10) => "00->10",
            (SquaresistorState::S00, SquaresistorState::S01) => "00->01",
            (SquaresistorState::S00, SquaresistorState::S11) => "00->11",
            (SquaresistorState::S10, SquaresistorState::S00) => "10->00",
            (SquaresistorState::S10, SquaresistorState::S01) => "10->01",
            (SquaresistorState::S10, SquaresistorState::S11) => "10->11",
            (SquaresistorState::S01, SquaresistorState::S00) => "01->00",
            (SquaresistorState::S01, SquaresistorState::S10) => "01->10",
            (SquaresistorState::S01, SquaresistorState::S11) => "01->11",
            (SquaresistorState::S11, SquaresistorState::S00) => "11->00",
            (SquaresistorState::S11, SquaresistorState::S10) => "11->10",
            (SquaresistorState::S11, SquaresistorState::S01) => "11->01",
            _ => "identity",
        }
    }

    #[must_use]
    pub const fn x_changes(self) -> bool {
        self.from.bits().0 != self.to.bits().0
    }

    #[must_use]
    pub const fn y_changes(self) -> bool {
        self.from.bits().1 != self.to.bits().1
    }
}

/// Matched vector controls defined by WP-SQ-062.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SquaresistorControlMode {
    CoupledVectorDevice,
    IndependentPair,
    SharedInfrastructureNoCrossGate,
    MatchedSeparateTransistors,
}

impl SquaresistorControlMode {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::CoupledVectorDevice => "coupled-vector-device",
            Self::IndependentPair => "independent-pair",
            Self::SharedInfrastructureNoCrossGate => "shared-infrastructure-no-cross-gate",
            Self::MatchedSeparateTransistors => "matched-separate-transistors",
        }
    }
}

/// One continuous alpha-power/subthreshold owner channel.
#[derive(Clone, Debug, PartialEq)]
pub struct AlphaPowerChannelParameters {
    pub threshold_voltage: Voltage,
    pub threshold_temperature_coefficient: VoltagePerKelvin,
    pub off_current: Current,
    pub subthreshold_slope_factor: Ratio,
    pub drive_coefficient: AlphaPowerDriveCoefficient,
    pub drive_temperature_exponent: Ratio,
    pub above_threshold_exponent: Ratio,
    pub channel_length_modulation: InverseVoltage,
    pub source_series_resistance: Resistance,
    pub drain_series_resistance: Resistance,
    pub input_capacitance: Capacitance,
    pub output_capacitance: Capacitance,
    pub miller_capacitance: Capacitance,
    pub nominal_temperature: Temperature,
}

/// Static threshold-control and body-coupling terms.
#[derive(Clone, Debug, PartialEq)]
pub struct StaticCouplingParameters {
    pub gate_x_from_y: Ratio,
    pub gate_y_from_x: Ratio,
    pub body_to_x: Ratio,
    pub body_to_y: Ratio,
}

/// Additional gate coupling matrix used for displacement current.
#[derive(Clone, Debug, PartialEq)]
pub struct CapacitiveCouplingMatrix {
    pub c_xx: Capacitance,
    pub c_xy: Capacitance,
    pub c_yx: Capacitance,
    pub c_yy: Capacitance,
}

/// One shared-source packet.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedSourceParameters {
    pub resistance: Resistance,
    pub capacitance: Capacitance,
}

/// One shared thermal packet.
#[derive(Clone, Debug, PartialEq)]
pub struct ThermalCouplingParameters {
    pub resistance: KelvinPerWatt,
}

/// Fixed drain supplies and load capacitances.
#[derive(Clone, Debug, PartialEq)]
pub struct DrainLoadParameters {
    pub drain_x_supply: Voltage,
    pub drain_y_supply: Voltage,
    pub drain_x_load_capacitance: Capacitance,
    pub drain_y_load_capacitance: Capacitance,
}

/// Fixed digital levels for the two gate controls.
#[derive(Clone, Debug, PartialEq)]
pub struct DigitalVoltageLevels {
    pub gate_x_low: Voltage,
    pub gate_x_high: Voltage,
    pub gate_y_low: Voltage,
    pub gate_y_high: Voltage,
}

impl DigitalVoltageLevels {
    #[must_use]
    pub fn voltages_for_state(&self, state: SquaresistorState) -> (Voltage, Voltage) {
        let (x, y) = state.bits();
        (
            if x { self.gate_x_high } else { self.gate_x_low },
            if y { self.gate_y_high } else { self.gate_y_low },
        )
    }
}

/// Fixed per-axis digital current thresholds.
#[derive(Clone, Debug, PartialEq)]
pub struct CurrentThresholds {
    pub axis_x: Current,
    pub axis_y: Current,
}

/// Fixed timing for every transient transition.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitionTiming {
    pub precharge: Time,
    pub slew: Time,
    pub skew: Time,
    pub settle: Time,
}

/// Deterministic solver and derivative settings.
#[derive(Clone, Debug, PartialEq)]
pub struct SolverSettings {
    pub operating_point_tolerance: Ratio,
    pub current_tolerance: Current,
    pub max_iterations: u32,
    pub damping: Ratio,
    pub series_iterations: u32,
    pub derivative_delta: Voltage,
    pub time_step: Time,
    pub max_time_steps: usize,
}

/// One complete typed parameter packet.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorParameterPacket {
    pub profile_id: String,
    pub profile_summary: String,
    pub provenance_note: String,
    pub synthetic: bool,
    pub channel_x: AlphaPowerChannelParameters,
    pub channel_y: AlphaPowerChannelParameters,
    pub static_coupling: StaticCouplingParameters,
    pub capacitive_coupling: CapacitiveCouplingMatrix,
    pub shared_source: SharedSourceParameters,
    pub thermal_coupling: ThermalCouplingParameters,
    pub loads: DrainLoadParameters,
    pub voltage_levels: DigitalVoltageLevels,
    pub thresholds: CurrentThresholds,
    pub ambient_temperature: Temperature,
    pub body_bias: Voltage,
    pub timing: TransitionTiming,
    pub solver: SolverSettings,
}

/// Solver diagnostics retained at every operating point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolverDiagnostics {
    pub iterations: u32,
    pub residual: Ratio,
    pub converged: bool,
}

/// Small-signal gate-current derivatives at one operating point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GateConductanceMatrix {
    pub d_ix_d_gx: Transconductance,
    pub d_ix_d_gy: Transconductance,
    pub d_iy_d_gx: Transconductance,
    pub d_iy_d_gy: Transconductance,
}

/// Fixed-threshold classification of one current vector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SquaresistorClassification {
    pub x_high: bool,
    pub y_high: bool,
    pub state: SquaresistorState,
}

/// One DC state result.
#[derive(Clone, Debug, PartialEq)]
pub struct DcStateResult {
    pub state: SquaresistorState,
    pub gate_x: Voltage,
    pub gate_y: Voltage,
    pub drain_current_x: Current,
    pub drain_current_y: Current,
    pub scalar_current: Current,
    pub classification: SquaresistorClassification,
    pub classification_matches_requested: bool,
    pub static_power: Power,
    pub source_voltage: Voltage,
    pub device_temperature: Temperature,
    pub solver: SolverDiagnostics,
    pub transconductance: GateConductanceMatrix,
}

/// DC direct/cross swing and normalized disturbance metrics.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CouplingMetrics {
    pub direct_x_with_y_low: Current,
    pub direct_x_with_y_high: Current,
    pub direct_y_with_x_low: Current,
    pub direct_y_with_x_high: Current,
    pub cross_x_with_y_low: Current,
    pub cross_x_with_y_high: Current,
    pub cross_y_with_x_low: Current,
    pub cross_y_with_x_high: Current,
    pub rho_xy: Ratio,
    pub rho_yx: Ratio,
}

/// All four DC states with fixed-threshold characterization.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorDcSweep {
    pub states: [DcStateResult; 4],
    pub metrics: CouplingMetrics,
    pub thresholds: CurrentThresholds,
    pub all_states_classify_correctly: bool,
}

/// Supplied terminal energy plus a separately reported internal shared-element partition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TerminalEnergy {
    pub gate_x: Energy,
    pub gate_y: Energy,
    pub drain_x: Energy,
    pub drain_y: Energy,
    pub shared_source: Energy,
}

impl TerminalEnergy {
    /// Returns total supplied gate and drain terminal energy.
    ///
    /// # Errors
    ///
    /// Returns an error when the finite terminal values overflow while summed.
    pub fn total(self) -> Result<Energy, SquaresistorCompactError> {
        Energy::try_from(
            self.gate_x.joules()
                + self.gate_y.joules()
                + self.drain_x.joules()
                + self.drain_y.joules(),
        )
    }
}

/// One retained transient sample.
#[derive(Clone, Debug, PartialEq)]
pub struct TransientSample {
    pub time: Time,
    pub gate_x: Voltage,
    pub gate_y: Voltage,
    pub source_voltage: Voltage,
    pub device_temperature: Temperature,
    pub conduction_current_x: Current,
    pub conduction_current_y: Current,
    pub total_current_x: Current,
    pub total_current_y: Current,
    pub scalar_current: Current,
    pub classification: SquaresistorClassification,
    pub solver: SolverDiagnostics,
}

/// One directed transient result.
#[derive(Clone, Debug, PartialEq)]
pub struct TransitionResult {
    pub transition: SquaresistorTransition,
    pub duration: Time,
    pub delay_x: Option<Time>,
    pub delay_y: Option<Time>,
    pub overshoot_x: Current,
    pub overshoot_y: Current,
    pub unchanged_axis_disturbance_x: Option<Current>,
    pub unchanged_axis_disturbance_y: Option<Current>,
    pub temporary_misclassification: bool,
    pub temporary_misclassification_samples: usize,
    pub terminal_energy: TerminalEnergy,
    pub max_iterations: u32,
    pub max_residual: Ratio,
    pub samples: Vec<TransientSample>,
}

/// One full vector sweep for a packet and control mode.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorVectorSweep {
    pub profile_id: String,
    pub control: SquaresistorControlMode,
    pub dc: SquaresistorDcSweep,
    pub transitions: [TransitionResult; 12],
}

/// The scalar-collapse negative control derived from one coupled sweep.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorScalarCollapseSweep {
    pub source: SquaresistorVectorSweep,
    pub ordered_states_by_scalar_current: [SquaresistorState; 4],
    pub indistinguishable_01_10: bool,
    pub supports_vector_contract: bool,
}

/// One vector report entry.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorVectorReportEntry {
    pub entry_id: String,
    pub purpose: String,
    pub packet: SquaresistorParameterPacket,
    pub sweep: SquaresistorVectorSweep,
}

/// One scalar-control report entry.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorScalarReportEntry {
    pub entry_id: String,
    pub purpose: String,
    pub packet: SquaresistorParameterPacket,
    pub sweep: SquaresistorScalarCollapseSweep,
}

/// Mixed report entries in canonical order.
#[derive(Clone, Debug, PartialEq)]
pub enum SquaresistorReportEntry {
    Vector(SquaresistorVectorReportEntry),
    ScalarCollapse(SquaresistorScalarReportEntry),
}

/// One canonical provenance-bearing compact-model report.
#[derive(Clone, Debug, PartialEq)]
pub struct SquaresistorCompactReport {
    pub schema: String,
    pub tool_version: String,
    pub evidence_state: String,
    pub wave_id: String,
    pub device_wave_id: String,
    pub governing_device_spec: String,
    pub governing_compact_spec: String,
    pub claim_boundary: String,
    pub synthetic_notice: String,
    pub entries: Vec<SquaresistorReportEntry>,
}

/// Simulates one full vector sweep under the declared control mode.
///
/// # Errors
///
/// Returns an error for invalid parameters or any explicit convergence failure.
pub fn simulate_squaresistor_vector_sweep(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
) -> Result<SquaresistorVectorSweep, SquaresistorCompactError> {
    validate_packet(packet)?;
    let control_packet = apply_control(packet, control);
    let states =
        SquaresistorState::ALL.map(|state| simulate_dc_state(&control_packet, control, state));
    let states = collect_array(states)?;
    let metrics = compute_coupling_metrics(&states)?;
    let all_states_classify_correctly = states
        .iter()
        .all(|state| state.classification_matches_requested);
    let dc = SquaresistorDcSweep {
        states,
        metrics,
        thresholds: control_packet.thresholds.clone(),
        all_states_classify_correctly,
    };
    let transitions = SquaresistorTransition::ALL_NONIDENTITY
        .map(|transition| simulate_transition(&control_packet, control, transition, &dc.states));
    let transitions = collect_array(transitions)?;
    Ok(SquaresistorVectorSweep {
        profile_id: control_packet.profile_id.clone(),
        control,
        dc,
        transitions,
    })
}

/// Evaluates the scalar-collapse negative control over the coupled-device sweep.
///
/// # Errors
///
/// Returns an error for invalid parameters or any explicit convergence failure.
pub fn simulate_scalar_collapse_control(
    packet: &SquaresistorParameterPacket,
) -> Result<SquaresistorScalarCollapseSweep, SquaresistorCompactError> {
    let source =
        simulate_squaresistor_vector_sweep(packet, SquaresistorControlMode::CoupledVectorDevice)?;
    let mut ordered = source.dc.states.clone().map(|state| state.state);
    ordered.sort_by(|left, right| {
        let left_current = scalar_current_by_state(&source.dc.states, *left).unwrap_or(0.0);
        let right_current = scalar_current_by_state(&source.dc.states, *right).unwrap_or(0.0);
        left_current
            .total_cmp(&right_current)
            .then_with(|| left.cmp(right))
    });
    let scalar_01 = scalar_current_by_state(&source.dc.states, SquaresistorState::S01)
        .ok_or_else(|| invalid_parameter("source.dc.states", "01 state is missing"))?;
    let scalar_10 = scalar_current_by_state(&source.dc.states, SquaresistorState::S10)
        .ok_or_else(|| invalid_parameter("source.dc.states", "10 state is missing"))?;
    let indistinguishable_01_10 =
        (scalar_01 - scalar_10).abs() <= packet.solver.current_tolerance.amperes();
    Ok(SquaresistorScalarCollapseSweep {
        source,
        ordered_states_by_scalar_current: ordered,
        indistinguishable_01_10,
        supports_vector_contract: false,
    })
}

/// Returns the balanced synthetic WP-SQ-062 parameter packet.
#[must_use]
pub fn synthetic_balanced_squaresistor_packet() -> SquaresistorParameterPacket {
    synthetic_balanced_packet()
}

/// Returns the asymmetric synthetic WP-SQ-062 parameter packet.
#[must_use]
pub fn synthetic_asymmetric_squaresistor_packet() -> SquaresistorParameterPacket {
    synthetic_asymmetric_packet()
}

/// Returns the positive-cross-coupling synthetic WP-SQ-062 packet.
#[must_use]
pub fn synthetic_positive_cross_squaresistor_packet() -> SquaresistorParameterPacket {
    synthetic_positive_cross_packet()
}

/// Returns the mixed-sign cross-coupling synthetic WP-SQ-062 packet.
#[must_use]
pub fn synthetic_negative_cross_squaresistor_packet() -> SquaresistorParameterPacket {
    synthetic_negative_cross_packet()
}

/// Returns the synthetic PVT-like variation-corner WP-SQ-062 packet.
#[must_use]
pub fn synthetic_variation_corner_squaresistor_packet() -> SquaresistorParameterPacket {
    synthetic_variation_corner_packet()
}

fn build_vector_report_entry(
    entry_id: &str,
    purpose: &str,
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
) -> Result<SquaresistorReportEntry, SquaresistorCompactError> {
    let effective_packet = apply_control(packet, control);
    Ok(SquaresistorReportEntry::Vector(
        SquaresistorVectorReportEntry {
            entry_id: entry_id.to_owned(),
            purpose: purpose.to_owned(),
            packet: effective_packet,
            sweep: simulate_squaresistor_vector_sweep(packet, control)?,
        },
    ))
}

fn build_scalar_report_entry(
    entry_id: &str,
    purpose: &str,
    packet: &SquaresistorParameterPacket,
) -> Result<SquaresistorReportEntry, SquaresistorCompactError> {
    Ok(SquaresistorReportEntry::ScalarCollapse(
        SquaresistorScalarReportEntry {
            entry_id: entry_id.to_owned(),
            purpose: purpose.to_owned(),
            packet: apply_control(packet, SquaresistorControlMode::CoupledVectorDevice),
            sweep: simulate_scalar_collapse_control(packet)?,
        },
    ))
}

/// Builds the fixed WP-SQ-062 synthetic sweep report.
///
/// # Errors
///
/// Returns an error for invalid parameters or any explicit convergence failure.
pub fn generate_squaresistor_compact_reference_report(
) -> Result<SquaresistorCompactReport, SquaresistorCompactError> {
    let balanced = synthetic_balanced_packet();
    let positive_cross = synthetic_positive_cross_packet();
    let negative_cross = synthetic_negative_cross_packet();
    let asymmetric = synthetic_asymmetric_packet();
    let variation = synthetic_variation_corner_packet();

    let entries = vec![
        build_vector_report_entry(
            "synthetic-balanced-coupled",
            "balanced synthetic coupled-device baseline",
            &balanced,
            SquaresistorControlMode::CoupledVectorDevice,
        )?,
        build_vector_report_entry(
            "synthetic-asymmetric-coupled",
            "direct-channel and load asymmetry synthetic sweep point",
            &asymmetric,
            SquaresistorControlMode::CoupledVectorDevice,
        )?,
        build_vector_report_entry(
            "synthetic-positive-cross-coupled",
            "positive signed static and capacitive cross coupling point",
            &positive_cross,
            SquaresistorControlMode::CoupledVectorDevice,
        )?,
        build_vector_report_entry(
            "synthetic-negative-cross-coupled",
            "mixed-sign static cross-coupling point",
            &negative_cross,
            SquaresistorControlMode::CoupledVectorDevice,
        )?,
        build_vector_report_entry(
            "synthetic-variation-corner",
            "supply, temperature, slew/skew, and threshold-drive variation point",
            &variation,
            SquaresistorControlMode::CoupledVectorDevice,
        )?,
        build_vector_report_entry(
            "synthetic-balanced-independent-pair",
            "exact zero-coupling independent-pair control",
            &balanced,
            SquaresistorControlMode::IndependentPair,
        )?,
        build_vector_report_entry(
            "synthetic-balanced-shared-no-cross-gate",
            "shared source/body/thermal control with no direct cross gate",
            &balanced,
            SquaresistorControlMode::SharedInfrastructureNoCrossGate,
        )?,
        build_vector_report_entry(
            "synthetic-balanced-matched-separate",
            "matched separate-transistor control",
            &balanced,
            SquaresistorControlMode::MatchedSeparateTransistors,
        )?,
        build_scalar_report_entry(
            "synthetic-balanced-scalar-collapse",
            "single-scalar-output negative control",
            &balanced,
        )?,
    ];

    Ok(SquaresistorCompactReport {
        schema: REPORT_SCHEMA.to_owned(),
        tool_version: env!("CARGO_PKG_VERSION").to_owned(),
        evidence_state: "simulated".to_owned(),
        wave_id: "WP-SQ-062".to_owned(),
        device_wave_id: "WP-SQ-061".to_owned(),
        governing_device_spec: "specs/SQUARESISTOR-DEVICE.md".to_owned(),
        governing_compact_spec: "specs/SQUARESISTOR-COMPACT-MODEL.md".to_owned(),
        claim_boundary:
            "synthetic coupled compact model only; not SPICE, TCAD, or a silicon claim".to_owned(),
        synthetic_notice:
            "synthetic parameter packets only; values are deterministic fixtures, not fabricated silicon measurements"
                .to_owned(),
        entries,
    })
}

/// Serializes one report to the canonical tracked text format.
///
/// # Errors
///
/// Returns an error when a derived finite quantity, such as supplied terminal
/// energy, overflows during serialization.
pub fn serialize_squaresistor_compact_report(
    report: &SquaresistorCompactReport,
) -> Result<String, SquaresistorCompactError> {
    let mut output = String::new();
    writeln!(output, "schema={}", report.schema).expect("writing to String cannot fail");
    writeln!(output, "tool_version={}", report.tool_version)
        .expect("writing to String cannot fail");
    writeln!(output, "wave_id={}", report.wave_id).expect("writing to String cannot fail");
    writeln!(output, "device_wave_id={}", report.device_wave_id)
        .expect("writing to String cannot fail");
    writeln!(output, "evidence_state={}", report.evidence_state)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "governing_device_spec={}",
        report.governing_device_spec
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
    writeln!(output, "entry_count={}", report.entries.len())
        .expect("writing to String cannot fail");
    for entry in &report.entries {
        match entry {
            SquaresistorReportEntry::Vector(vector) => {
                write_vector_entry(&mut output, vector)?;
            }
            SquaresistorReportEntry::ScalarCollapse(scalar) => {
                write_scalar_entry(&mut output, scalar)?;
            }
        }
    }
    Ok(output)
}

fn write_vector_entry(
    output: &mut String,
    entry: &SquaresistorVectorReportEntry,
) -> Result<(), SquaresistorCompactError> {
    writeln!(output, "[entry={}]", entry.entry_id).expect("writing to String cannot fail");
    writeln!(output, "kind=vector").expect("writing to String cannot fail");
    writeln!(output, "purpose={}", encode_value(&entry.purpose))
        .expect("writing to String cannot fail");
    writeln!(output, "control={}", entry.sweep.control.label())
        .expect("writing to String cannot fail");
    write_packet(output, &entry.packet);
    write_dc_sweep(output, &entry.sweep.dc);
    for transition in &entry.sweep.transitions {
        write_transition(output, transition)?;
    }
    Ok(())
}

fn write_scalar_entry(
    output: &mut String,
    entry: &SquaresistorScalarReportEntry,
) -> Result<(), SquaresistorCompactError> {
    writeln!(output, "[entry={}]", entry.entry_id).expect("writing to String cannot fail");
    writeln!(output, "kind=scalar-collapse").expect("writing to String cannot fail");
    writeln!(output, "purpose={}", encode_value(&entry.purpose))
        .expect("writing to String cannot fail");
    write_packet(output, &entry.packet);
    writeln!(
        output,
        "supports_vector_contract={}",
        entry.sweep.supports_vector_contract
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "indistinguishable_01_10={}",
        entry.sweep.indistinguishable_01_10
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "scalar_order={}",
        entry
            .sweep
            .ordered_states_by_scalar_current
            .iter()
            .map(|state| state.label())
            .collect::<Vec<_>>()
            .join(",")
    )
    .expect("writing to String cannot fail");
    write_dc_sweep(output, &entry.sweep.source.dc);
    for transition in &entry.sweep.source.transitions {
        write_transition(output, transition)?;
    }
    Ok(())
}

fn write_packet(output: &mut String, packet: &SquaresistorParameterPacket) {
    writeln!(output, "profile_id={}", encode_value(&packet.profile_id))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "profile_summary={}",
        encode_value(&packet.profile_summary)
    )
    .expect("writing to String cannot fail");
    writeln!(output, "synthetic={}", packet.synthetic).expect("writing to String cannot fail");
    writeln!(
        output,
        "provenance_note={}",
        encode_value(&packet.provenance_note)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "ambient_temperature_K={}",
        format_real(packet.ambient_temperature.kelvin())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "body_bias_V={}",
        format_real(packet.body_bias.volts())
    )
    .expect("writing to String cannot fail");
    write_channel(output, "x", &packet.channel_x);
    write_channel(output, "y", &packet.channel_y);
    writeln!(output, "[static-coupling]").expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_x_from_y={}",
        format_real(packet.static_coupling.gate_x_from_y.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_y_from_x={}",
        format_real(packet.static_coupling.gate_y_from_x.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "body_to_x={}",
        format_real(packet.static_coupling.body_to_x.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "body_to_y={}",
        format_real(packet.static_coupling.body_to_y.value())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[capacitance-matrix]").expect("writing to String cannot fail");
    writeln!(
        output,
        "c_xx_F={}",
        format_real(packet.capacitive_coupling.c_xx.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "c_xy_F={}",
        format_real(packet.capacitive_coupling.c_xy.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "c_yx_F={}",
        format_real(packet.capacitive_coupling.c_yx.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "c_yy_F={}",
        format_real(packet.capacitive_coupling.c_yy.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[shared-source]").expect("writing to String cannot fail");
    writeln!(
        output,
        "resistance_ohm={}",
        format_real(packet.shared_source.resistance.ohms())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "capacitance_F={}",
        format_real(packet.shared_source.capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[thermal-coupling]").expect("writing to String cannot fail");
    writeln!(
        output,
        "resistance_K_per_W={}",
        format_real(packet.thermal_coupling.resistance.kelvin_per_watt())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[loads]").expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_x_supply_V={}",
        format_real(packet.loads.drain_x_supply.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_y_supply_V={}",
        format_real(packet.loads.drain_y_supply.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_x_load_capacitance_F={}",
        format_real(packet.loads.drain_x_load_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_y_load_capacitance_F={}",
        format_real(packet.loads.drain_y_load_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[voltage-levels]").expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_x_low_V={}",
        format_real(packet.voltage_levels.gate_x_low.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_x_high_V={}",
        format_real(packet.voltage_levels.gate_x_high.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_y_low_V={}",
        format_real(packet.voltage_levels.gate_y_low.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_y_high_V={}",
        format_real(packet.voltage_levels.gate_y_high.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[thresholds]").expect("writing to String cannot fail");
    writeln!(
        output,
        "axis_x_A={}",
        format_real(packet.thresholds.axis_x.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "axis_y_A={}",
        format_real(packet.thresholds.axis_y.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[timing]").expect("writing to String cannot fail");
    writeln!(
        output,
        "precharge_s={}",
        format_real(packet.timing.precharge.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "slew_s={}",
        format_real(packet.timing.slew.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "skew_s={}",
        format_real(packet.timing.skew.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "settle_s={}",
        format_real(packet.timing.settle.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[solver]").expect("writing to String cannot fail");
    writeln!(
        output,
        "operating_point_tolerance={}",
        format_real(packet.solver.operating_point_tolerance.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "current_tolerance_A={}",
        format_real(packet.solver.current_tolerance.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "max_iterations={}", packet.solver.max_iterations)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "damping={}",
        format_real(packet.solver.damping.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "series_iterations={}",
        packet.solver.series_iterations
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "derivative_delta_V={}",
        format_real(packet.solver.derivative_delta.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "time_step_s={}",
        format_real(packet.solver.time_step.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "max_time_steps={}", packet.solver.max_time_steps)
        .expect("writing to String cannot fail");
}

fn write_channel(output: &mut String, axis: &str, channel: &AlphaPowerChannelParameters) {
    writeln!(output, "[channel={axis}]").expect("writing to String cannot fail");
    writeln!(
        output,
        "threshold_voltage_V={}",
        format_real(channel.threshold_voltage.volts())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "threshold_temperature_coefficient_V_per_K={}",
        format_real(channel.threshold_temperature_coefficient.volts_per_kelvin())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "off_current_A={}",
        format_real(channel.off_current.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "subthreshold_slope_factor={}",
        format_real(channel.subthreshold_slope_factor.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drive_coefficient_A_per_V_alpha={}",
        format_real(channel.drive_coefficient.amperes_per_volt_alpha())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drive_temperature_exponent={}",
        format_real(channel.drive_temperature_exponent.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "above_threshold_exponent={}",
        format_real(channel.above_threshold_exponent.value())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "channel_length_modulation_per_V={}",
        format_real(channel.channel_length_modulation.per_volt())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "source_series_resistance_ohm={}",
        format_real(channel.source_series_resistance.ohms())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_series_resistance_ohm={}",
        format_real(channel.drain_series_resistance.ohms())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "input_capacitance_F={}",
        format_real(channel.input_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "output_capacitance_F={}",
        format_real(channel.output_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "miller_capacitance_F={}",
        format_real(channel.miller_capacitance.farads())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "nominal_temperature_K={}",
        format_real(channel.nominal_temperature.kelvin())
    )
    .expect("writing to String cannot fail");
}

fn write_dc_sweep(output: &mut String, dc: &SquaresistorDcSweep) {
    writeln!(
        output,
        "all_states_classify_correctly={}",
        dc.all_states_classify_correctly
    )
    .expect("writing to String cannot fail");
    writeln!(output, "[dc-metrics]").expect("writing to String cannot fail");
    writeln!(
        output,
        "direct_x_with_y_low_A={}",
        format_real(dc.metrics.direct_x_with_y_low.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "direct_x_with_y_high_A={}",
        format_real(dc.metrics.direct_x_with_y_high.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "direct_y_with_x_low_A={}",
        format_real(dc.metrics.direct_y_with_x_low.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "direct_y_with_x_high_A={}",
        format_real(dc.metrics.direct_y_with_x_high.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "cross_x_with_y_low_A={}",
        format_real(dc.metrics.cross_x_with_y_low.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "cross_x_with_y_high_A={}",
        format_real(dc.metrics.cross_x_with_y_high.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "cross_y_with_x_low_A={}",
        format_real(dc.metrics.cross_y_with_x_low.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "cross_y_with_x_high_A={}",
        format_real(dc.metrics.cross_y_with_x_high.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "rho_xy={}", format_real(dc.metrics.rho_xy.value()))
        .expect("writing to String cannot fail");
    writeln!(output, "rho_yx={}", format_real(dc.metrics.rho_yx.value()))
        .expect("writing to String cannot fail");
    for state in &dc.states {
        writeln!(output, "[state={}]", state.state.label()).expect("writing to String cannot fail");
        writeln!(output, "gate_x_V={}", format_real(state.gate_x.volts()))
            .expect("writing to String cannot fail");
        writeln!(output, "gate_y_V={}", format_real(state.gate_y.volts()))
            .expect("writing to String cannot fail");
        writeln!(
            output,
            "drain_current_x_A={}",
            format_real(state.drain_current_x.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "drain_current_y_A={}",
            format_real(state.drain_current_y.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "scalar_current_A={}",
            format_real(state.scalar_current.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "classification={}",
            state.classification.state.label()
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "classification_matches_requested={}",
            state.classification_matches_requested
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "static_power_W={}",
            format_real(state.static_power.watts())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "source_voltage_V={}",
            format_real(state.source_voltage.volts())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "device_temperature_K={}",
            format_real(state.device_temperature.kelvin())
        )
        .expect("writing to String cannot fail");
        writeln!(output, "solver_iterations={}", state.solver.iterations)
            .expect("writing to String cannot fail");
        writeln!(
            output,
            "solver_residual={}",
            format_real(state.solver.residual.value())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "d_ix_d_gx_S={}",
            format_real(state.transconductance.d_ix_d_gx.siemens())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "d_ix_d_gy_S={}",
            format_real(state.transconductance.d_ix_d_gy.siemens())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "d_iy_d_gx_S={}",
            format_real(state.transconductance.d_iy_d_gx.siemens())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "d_iy_d_gy_S={}",
            format_real(state.transconductance.d_iy_d_gy.siemens())
        )
        .expect("writing to String cannot fail");
    }
}

fn write_transition(
    output: &mut String,
    transition: &TransitionResult,
) -> Result<(), SquaresistorCompactError> {
    writeln!(output, "[transition={}]", transition.transition.label())
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "duration_s={}",
        format_real(transition.duration.seconds())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "delay_x_s={}", maybe_time(transition.delay_x))
        .expect("writing to String cannot fail");
    writeln!(output, "delay_y_s={}", maybe_time(transition.delay_y))
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "overshoot_x_A={}",
        format_real(transition.overshoot_x.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "overshoot_y_A={}",
        format_real(transition.overshoot_y.amperes())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "unchanged_axis_disturbance_x_A={}",
        maybe_current(transition.unchanged_axis_disturbance_x)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "unchanged_axis_disturbance_y_A={}",
        maybe_current(transition.unchanged_axis_disturbance_y)
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "temporary_misclassification={}",
        transition.temporary_misclassification
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "temporary_misclassification_samples={}",
        transition.temporary_misclassification_samples
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_x_energy_J={}",
        format_real(transition.terminal_energy.gate_x.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "gate_y_energy_J={}",
        format_real(transition.terminal_energy.gate_y.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_x_energy_J={}",
        format_real(transition.terminal_energy.drain_x.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "drain_y_energy_J={}",
        format_real(transition.terminal_energy.drain_y.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "shared_source_energy_J={}",
        format_real(transition.terminal_energy.shared_source.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(
        output,
        "total_energy_J={}",
        format_real(transition.terminal_energy.total()?.joules())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "max_iterations={}", transition.max_iterations)
        .expect("writing to String cannot fail");
    writeln!(
        output,
        "max_residual={}",
        format_real(transition.max_residual.value())
    )
    .expect("writing to String cannot fail");
    writeln!(output, "sample_count={}", transition.samples.len())
        .expect("writing to String cannot fail");
    for (index, sample) in transition.samples.iter().enumerate() {
        writeln!(
            output,
            "[sample={};index={index}]",
            transition.transition.label()
        )
        .expect("writing to String cannot fail");
        writeln!(output, "time_s={}", format_real(sample.time.seconds()))
            .expect("writing to String cannot fail");
        writeln!(output, "gate_x_V={}", format_real(sample.gate_x.volts()))
            .expect("writing to String cannot fail");
        writeln!(output, "gate_y_V={}", format_real(sample.gate_y.volts()))
            .expect("writing to String cannot fail");
        writeln!(
            output,
            "source_voltage_V={}",
            format_real(sample.source_voltage.volts())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "device_temperature_K={}",
            format_real(sample.device_temperature.kelvin())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "conduction_current_x_A={}",
            format_real(sample.conduction_current_x.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "conduction_current_y_A={}",
            format_real(sample.conduction_current_y.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "total_current_x_A={}",
            format_real(sample.total_current_x.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "total_current_y_A={}",
            format_real(sample.total_current_y.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "scalar_current_A={}",
            format_real(sample.scalar_current.amperes())
        )
        .expect("writing to String cannot fail");
        writeln!(
            output,
            "classification={}",
            sample.classification.state.label()
        )
        .expect("writing to String cannot fail");
        writeln!(output, "solver_iterations={}", sample.solver.iterations)
            .expect("writing to String cannot fail");
        writeln!(
            output,
            "solver_residual={}",
            format_real(sample.solver.residual.value())
        )
        .expect("writing to String cannot fail");
    }
    Ok(())
}

fn validate_packet(packet: &SquaresistorParameterPacket) -> Result<(), SquaresistorCompactError> {
    if packet.profile_id.trim().is_empty() {
        return Err(invalid_parameter("profile_id", "must not be empty"));
    }
    if packet.profile_summary.trim().is_empty() {
        return Err(invalid_parameter("profile_summary", "must not be empty"));
    }
    if packet.provenance_note.trim().is_empty() {
        return Err(invalid_parameter("provenance_note", "must not be empty"));
    }
    validate_channel("channel_x", &packet.channel_x)?;
    validate_channel("channel_y", &packet.channel_y)?;
    validate_capacitance_matrix(&packet.capacitive_coupling)?;
    validate_voltage_levels(&packet.voltage_levels)?;
    validate_thresholds(&packet.thresholds)?;
    validate_timing(&packet.timing)?;
    validate_solver(&packet.solver)?;
    ensure_nonnegative(
        "shared_source.resistance",
        packet.shared_source.resistance.ohms(),
    )?;
    ensure_nonnegative(
        "shared_source.capacitance",
        packet.shared_source.capacitance.farads(),
    )?;
    ensure_nonnegative(
        "thermal_coupling.resistance",
        packet.thermal_coupling.resistance.kelvin_per_watt(),
    )?;
    ensure_positive("ambient_temperature", packet.ambient_temperature.kelvin())?;
    ensure_nonnegative(
        "drain_x_load_capacitance",
        packet.loads.drain_x_load_capacitance.farads(),
    )?;
    ensure_nonnegative(
        "drain_y_load_capacitance",
        packet.loads.drain_y_load_capacitance.farads(),
    )?;
    Ok(())
}

fn validate_channel(
    label: &str,
    channel: &AlphaPowerChannelParameters,
) -> Result<(), SquaresistorCompactError> {
    ensure_positive(
        &format!("{label}.off_current"),
        channel.off_current.amperes(),
    )?;
    ensure_positive(
        &format!("{label}.subthreshold_slope_factor"),
        channel.subthreshold_slope_factor.value(),
    )?;
    ensure_positive(
        &format!("{label}.drive_coefficient"),
        channel.drive_coefficient.amperes_per_volt_alpha(),
    )?;
    ensure_positive(
        &format!("{label}.above_threshold_exponent"),
        channel.above_threshold_exponent.value(),
    )?;
    ensure_nonnegative(
        &format!("{label}.drive_temperature_exponent"),
        channel.drive_temperature_exponent.value(),
    )?;
    ensure_nonnegative(
        &format!("{label}.channel_length_modulation"),
        channel.channel_length_modulation.per_volt(),
    )?;
    ensure_nonnegative(
        &format!("{label}.source_series_resistance"),
        channel.source_series_resistance.ohms(),
    )?;
    ensure_nonnegative(
        &format!("{label}.drain_series_resistance"),
        channel.drain_series_resistance.ohms(),
    )?;
    ensure_nonnegative(
        &format!("{label}.input_capacitance"),
        channel.input_capacitance.farads(),
    )?;
    ensure_nonnegative(
        &format!("{label}.output_capacitance"),
        channel.output_capacitance.farads(),
    )?;
    ensure_nonnegative(
        &format!("{label}.miller_capacitance"),
        channel.miller_capacitance.farads(),
    )?;
    ensure_positive(
        &format!("{label}.nominal_temperature"),
        channel.nominal_temperature.kelvin(),
    )?;
    Ok(())
}

fn validate_capacitance_matrix(
    matrix: &CapacitiveCouplingMatrix,
) -> Result<(), SquaresistorCompactError> {
    let c_xx = matrix.c_xx.farads();
    let c_xy = matrix.c_xy.farads();
    let c_yx = matrix.c_yx.farads();
    let c_yy = matrix.c_yy.farads();
    let cap_scale = c_xx
        .abs()
        .max(c_xy.abs())
        .max(c_yx.abs())
        .max(c_yy.abs())
        .max(FLOAT_FLOOR);
    if (c_xy - c_yx).abs() > cap_scale * 1.0e-6 {
        return Err(SquaresistorCompactError::InvalidCapacitanceMatrix {
            reason: "cross entries must be symmetric in the passive synthetic model".to_owned(),
        });
    }
    if c_xx * c_yy - c_xy * c_yx < -(cap_scale * cap_scale * 1.0e-6) {
        return Err(SquaresistorCompactError::InvalidCapacitanceMatrix {
            reason: "matrix must be positive semidefinite".to_owned(),
        });
    }
    Ok(())
}

fn validate_voltage_levels(levels: &DigitalVoltageLevels) -> Result<(), SquaresistorCompactError> {
    if levels.gate_x_high.volts() <= levels.gate_x_low.volts() {
        return Err(invalid_parameter(
            "voltage_levels",
            "gate_x_high must exceed gate_x_low",
        ));
    }
    if levels.gate_y_high.volts() <= levels.gate_y_low.volts() {
        return Err(invalid_parameter(
            "voltage_levels",
            "gate_y_high must exceed gate_y_low",
        ));
    }
    Ok(())
}

fn validate_thresholds(thresholds: &CurrentThresholds) -> Result<(), SquaresistorCompactError> {
    ensure_positive("thresholds.axis_x", thresholds.axis_x.amperes())?;
    ensure_positive("thresholds.axis_y", thresholds.axis_y.amperes())?;
    Ok(())
}

fn validate_timing(timing: &TransitionTiming) -> Result<(), SquaresistorCompactError> {
    ensure_nonnegative("timing.precharge", timing.precharge.seconds())?;
    ensure_positive("timing.slew", timing.slew.seconds())?;
    ensure_nonnegative("timing.settle", timing.settle.seconds())?;
    Ok(())
}

fn validate_solver(settings: &SolverSettings) -> Result<(), SquaresistorCompactError> {
    ensure_positive(
        "solver.operating_point_tolerance",
        settings.operating_point_tolerance.value(),
    )?;
    ensure_positive(
        "solver.current_tolerance",
        settings.current_tolerance.amperes(),
    )?;
    if settings.max_iterations == 0 {
        return Err(invalid_parameter(
            "solver.max_iterations",
            "must be positive",
        ));
    }
    if !(0.0 < settings.damping.value() && settings.damping.value() <= 1.0) {
        return Err(invalid_parameter("solver.damping", "must lie in (0, 1]"));
    }
    if settings.series_iterations == 0 {
        return Err(invalid_parameter(
            "solver.series_iterations",
            "must be positive",
        ));
    }
    ensure_positive("solver.derivative_delta", settings.derivative_delta.volts())?;
    ensure_positive("solver.time_step", settings.time_step.seconds())?;
    if settings.max_time_steps < 2 {
        return Err(invalid_parameter(
            "solver.max_time_steps",
            "must be at least two",
        ));
    }
    Ok(())
}

fn simulate_dc_state(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
    state: SquaresistorState,
) -> Result<DcStateResult, SquaresistorCompactError> {
    let (gate_x, gate_y) = packet.voltage_levels.voltages_for_state(state);
    let point = solve_operating_point(
        packet,
        control,
        gate_x,
        gate_y,
        None,
        SourceNodeEquation::DcResistive,
        &format!("dc {}", state.label()),
    )?;
    let transconductance =
        estimate_transconductance(packet, control, state, gate_x, gate_y, &point)?;
    let classification = classify_vector(
        point.drain_current_x,
        point.drain_current_y,
        &packet.thresholds,
    );
    Ok(DcStateResult {
        state,
        gate_x,
        gate_y,
        drain_current_x: point.drain_current_x,
        drain_current_y: point.drain_current_y,
        scalar_current: Current::try_from(
            point.drain_current_x.amperes() + point.drain_current_y.amperes(),
        )?,
        classification,
        classification_matches_requested: classification.state == state,
        static_power: point.static_power,
        source_voltage: point.source_voltage,
        device_temperature: point.device_temperature,
        solver: point.solver,
        transconductance,
    })
}

fn compute_coupling_metrics(
    states: &[DcStateResult; 4],
) -> Result<CouplingMetrics, SquaresistorCompactError> {
    let state_00 = state_result(states, SquaresistorState::S00).expect("00 exists");
    let state_10 = state_result(states, SquaresistorState::S10).expect("10 exists");
    let state_01 = state_result(states, SquaresistorState::S01).expect("01 exists");
    let state_11 = state_result(states, SquaresistorState::S11).expect("11 exists");

    let direct_x_with_y_low = current_abs_diff(state_10.drain_current_x, state_00.drain_current_x)?;
    let direct_x_with_y_high =
        current_abs_diff(state_11.drain_current_x, state_01.drain_current_x)?;
    let direct_y_with_x_low = current_abs_diff(state_01.drain_current_y, state_00.drain_current_y)?;
    let direct_y_with_x_high =
        current_abs_diff(state_11.drain_current_y, state_10.drain_current_y)?;

    let cross_x_with_y_low = current_abs_diff(state_01.drain_current_x, state_00.drain_current_x)?;
    let cross_x_with_y_high = current_abs_diff(state_11.drain_current_x, state_10.drain_current_x)?;
    let cross_y_with_x_low = current_abs_diff(state_10.drain_current_y, state_00.drain_current_y)?;
    let cross_y_with_x_high = current_abs_diff(state_11.drain_current_y, state_01.drain_current_y)?;

    let direct_x_denominator =
        checked_direct_swing("DX(min)", direct_x_with_y_low, direct_x_with_y_high)?;
    let direct_y_denominator =
        checked_direct_swing("DY(min)", direct_y_with_x_low, direct_y_with_x_high)?;
    let rho_xy = Ratio::try_from(
        cross_x_with_y_low
            .amperes()
            .max(cross_x_with_y_high.amperes())
            / direct_x_denominator,
    )?;
    let rho_yx = Ratio::try_from(
        cross_y_with_x_low
            .amperes()
            .max(cross_y_with_x_high.amperes())
            / direct_y_denominator,
    )?;

    Ok(CouplingMetrics {
        direct_x_with_y_low,
        direct_x_with_y_high,
        direct_y_with_x_low,
        direct_y_with_x_high,
        cross_x_with_y_low,
        cross_x_with_y_high,
        cross_y_with_x_low,
        cross_y_with_x_high,
        rho_xy,
        rho_yx,
    })
}

fn checked_direct_swing(
    label: &'static str,
    first: Current,
    second: Current,
) -> Result<f64, SquaresistorCompactError> {
    let denominator = first.amperes().min(second.amperes());
    if denominator.is_finite() && denominator > 0.0 {
        Ok(denominator)
    } else {
        Err(SquaresistorCompactError::InvalidDirectSwing {
            label,
            value: denominator,
        })
    }
}

fn estimate_transconductance(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
    state: SquaresistorState,
    gate_x: Voltage,
    gate_y: Voltage,
    point: &OperatingPoint,
) -> Result<GateConductanceMatrix, SquaresistorCompactError> {
    let delta = packet.solver.derivative_delta.volts();
    let x_plus = Voltage::try_from(gate_x.volts() + delta)?;
    let x_minus = Voltage::try_from(gate_x.volts() - delta)?;
    let y_plus = Voltage::try_from(gate_y.volts() + delta)?;
    let y_minus = Voltage::try_from(gate_y.volts() - delta)?;
    let guess = Some(OperatingPointGuess::from(point));
    let d_ix_d_gx = finite_difference(
        solve_operating_point(
            packet,
            control,
            x_plus,
            gate_y,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x+"),
        )?
        .drain_current_x
        .amperes(),
        solve_operating_point(
            packet,
            control,
            x_minus,
            gate_y,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x-"),
        )?
        .drain_current_x
        .amperes(),
        delta,
    )?;
    let d_ix_d_gy = finite_difference(
        solve_operating_point(
            packet,
            control,
            gate_x,
            y_plus,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} y+"),
        )?
        .drain_current_x
        .amperes(),
        solve_operating_point(
            packet,
            control,
            gate_x,
            y_minus,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} y-"),
        )?
        .drain_current_x
        .amperes(),
        delta,
    )?;
    let d_iy_d_gx = finite_difference(
        solve_operating_point(
            packet,
            control,
            x_plus,
            gate_y,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x+ y"),
        )?
        .drain_current_y
        .amperes(),
        solve_operating_point(
            packet,
            control,
            x_minus,
            gate_y,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x- y"),
        )?
        .drain_current_y
        .amperes(),
        delta,
    )?;
    let d_iy_d_gy = finite_difference(
        solve_operating_point(
            packet,
            control,
            gate_x,
            y_plus,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x y+"),
        )?
        .drain_current_y
        .amperes(),
        solve_operating_point(
            packet,
            control,
            gate_x,
            y_minus,
            guess,
            SourceNodeEquation::DcResistive,
            &format!("gm {state:?} x y-"),
        )?
        .drain_current_y
        .amperes(),
        delta,
    )?;
    Ok(GateConductanceMatrix {
        d_ix_d_gx: Transconductance::try_from(d_ix_d_gx)?,
        d_ix_d_gy: Transconductance::try_from(d_ix_d_gy)?,
        d_iy_d_gx: Transconductance::try_from(d_iy_d_gx)?,
        d_iy_d_gy: Transconductance::try_from(d_iy_d_gy)?,
    })
}

fn simulate_transition(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
    transition: SquaresistorTransition,
    dc_states: &[DcStateResult; 4],
) -> Result<TransitionResult, SquaresistorCompactError> {
    let duration_seconds = packet.timing.precharge.seconds()
        + packet.timing.skew.seconds().abs()
        + packet.timing.slew.seconds()
        + packet.timing.settle.seconds();
    let duration = Time::try_from(duration_seconds)?;
    let step = packet.solver.time_step.seconds();
    let raw_steps = (duration_seconds / step).ceil();
    let mut step_count = usize::try_from(raw_steps as u64)
        .map_err(|_| invalid_parameter("solver.max_time_steps", "step count overflow"))?;
    step_count = step_count.saturating_add(1);
    if step_count > packet.solver.max_time_steps {
        return Err(invalid_parameter(
            "solver.max_time_steps",
            "transition requires more steps than allowed",
        ));
    }
    let start_point = state_result(dc_states, transition.from).expect("start state exists");
    let final_point = state_result(dc_states, transition.to).expect("end state exists");
    let mut samples = Vec::with_capacity(step_count);
    let mut previous_charges: Option<TerminalCharges> = None;
    let mut previous_sample: Option<TransientSample> = None;
    let mut energy = TerminalEnergy {
        gate_x: Energy::zero(),
        gate_y: Energy::zero(),
        drain_x: Energy::zero(),
        drain_y: Energy::zero(),
        shared_source: Energy::zero(),
    };
    let mut max_iterations = 0_u32;
    let mut max_residual = Ratio::zero();
    let mut guess = Some(OperatingPointGuess {
        source_voltage: start_point.source_voltage,
        device_temperature: start_point.device_temperature,
        drain_current_x: start_point.drain_current_x,
        drain_current_y: start_point.drain_current_y,
    });

    for index in 0..step_count {
        let time_seconds = if index + 1 == step_count {
            duration_seconds
        } else {
            step * count_to_f64(index)?
        };
        let time = Time::try_from(time_seconds)?;
        let (gate_x, gate_y) = gate_voltages_at(packet, transition, time_seconds)?;
        let source_equation = if let Some(previous_point) = previous_sample.as_ref() {
            let delta_t = Time::try_from(positive_time_interval(
                time_seconds,
                previous_point.time.seconds(),
            )?)?;
            SourceNodeEquation::TransientBackwardEuler {
                previous_source_voltage: previous_point.source_voltage,
                time_step: delta_t,
            }
        } else {
            SourceNodeEquation::DcResistive
        };
        let point = solve_operating_point(
            packet,
            control,
            gate_x,
            gate_y,
            guess,
            source_equation,
            &format!(
                "transition {} at {}",
                transition.label(),
                format_real(time_seconds)
            ),
        )?;
        max_iterations = max_iterations.max(point.solver.iterations);
        max_residual = Ratio::try_from(max_residual.value().max(point.solver.residual.value()))?;
        let charges = terminal_charges(packet, gate_x, gate_y, &point)?;
        let currents = if let Some(previous) = previous_charges {
            let delta_t = if let Some(previous_point) = previous_sample.as_ref() {
                positive_time_interval(time_seconds, previous_point.time.seconds())?
            } else {
                step
            };
            TerminalCurrents::from_charge_delta(previous, charges, delta_t)?
        } else {
            TerminalCurrents::zero()
        };
        let total_current_x = Current::try_from(
            point.drain_current_x.amperes() + currents.drain_x_displacement.amperes(),
        )?;
        let total_current_y = Current::try_from(
            point.drain_current_y.amperes() + currents.drain_y_displacement.amperes(),
        )?;
        let scalar_current =
            Current::try_from(total_current_x.amperes() + total_current_y.amperes())?;
        let classification = classify_vector(total_current_x, total_current_y, &packet.thresholds);
        let sample = TransientSample {
            time,
            gate_x,
            gate_y,
            source_voltage: point.source_voltage,
            device_temperature: point.device_temperature,
            conduction_current_x: point.drain_current_x,
            conduction_current_y: point.drain_current_y,
            total_current_x,
            total_current_y,
            scalar_current,
            classification,
            solver: point.solver,
        };

        if let Some(previous_point) = previous_sample.as_ref() {
            // Charge-delta currents are averages over the current interval,
            // so they apply at both endpoints of this interval.
            let delta_t = positive_time_interval(time_seconds, previous_point.time.seconds())?;
            energy.gate_x = energy.gate_x.add_positive(trapezoid_positive_work(
                previous_point.gate_x.volts(),
                sample.gate_x.volts(),
                currents.gate_x_displacement.amperes(),
                currents.gate_x_displacement.amperes(),
                delta_t,
            ))?;
            energy.gate_y = energy.gate_y.add_positive(trapezoid_positive_work(
                previous_point.gate_y.volts(),
                sample.gate_y.volts(),
                currents.gate_y_displacement.amperes(),
                currents.gate_y_displacement.amperes(),
                delta_t,
            ))?;
            energy.drain_x = energy.drain_x.add_positive(trapezoid_positive_work(
                packet.loads.drain_x_supply.volts(),
                packet.loads.drain_x_supply.volts(),
                previous_point.conduction_current_x.amperes()
                    + currents.drain_x_displacement.amperes(),
                sample.total_current_x.amperes(),
                delta_t,
            ))?;
            energy.drain_y = energy.drain_y.add_positive(trapezoid_positive_work(
                packet.loads.drain_y_supply.volts(),
                packet.loads.drain_y_supply.volts(),
                previous_point.conduction_current_y.amperes()
                    + currents.drain_y_displacement.amperes(),
                sample.total_current_y.amperes(),
                delta_t,
            ))?;
            let shared_resistance = packet.shared_source.resistance.ohms();
            let (previous_shared_current, current_shared_current) = if shared_resistance == 0.0 {
                (0.0, 0.0)
            } else {
                (
                    previous_point.source_voltage.volts() / shared_resistance
                        + currents.shared_source_displacement.amperes(),
                    sample.source_voltage.volts() / shared_resistance
                        + currents.shared_source_displacement.amperes(),
                )
            };
            energy.shared_source = energy.shared_source.add_positive(trapezoid_positive_work(
                previous_point.source_voltage.volts(),
                sample.source_voltage.volts(),
                previous_shared_current,
                current_shared_current,
                delta_t,
            ))?;
        }

        guess = Some(OperatingPointGuess::from(&point));
        previous_charges = Some(charges);
        previous_sample = Some(sample.clone());
        samples.push(sample);
    }

    let final_state = transition.to;
    let delay_x = stable_delay(&samples, transition, final_state, Axis::X, &packet.timing);
    let delay_y = stable_delay(&samples, transition, final_state, Axis::Y, &packet.timing);
    let overshoot_x = compute_overshoot(
        &samples,
        start_point.drain_current_x,
        final_point.drain_current_x,
        Axis::X,
    )?;
    let overshoot_y = compute_overshoot(
        &samples,
        start_point.drain_current_y,
        final_point.drain_current_y,
        Axis::Y,
    )?;
    let unchanged_axis_disturbance_x =
        unchanged_axis_disturbance(&samples, transition, final_point.drain_current_x, Axis::X)?;
    let unchanged_axis_disturbance_y =
        unchanged_axis_disturbance(&samples, transition, final_point.drain_current_y, Axis::Y)?;
    let temporary_misclassification_samples = samples
        .iter()
        .filter(|sample| {
            sample.classification.state != transition.from
                && sample.classification.state != transition.to
        })
        .count();

    Ok(TransitionResult {
        transition,
        duration,
        delay_x,
        delay_y,
        overshoot_x,
        overshoot_y,
        unchanged_axis_disturbance_x,
        unchanged_axis_disturbance_y,
        temporary_misclassification: temporary_misclassification_samples > 0,
        temporary_misclassification_samples,
        terminal_energy: energy,
        max_iterations,
        max_residual,
        samples,
    })
}

#[derive(Clone, Copy)]
struct OperatingPointGuess {
    source_voltage: Voltage,
    device_temperature: Temperature,
    drain_current_x: Current,
    drain_current_y: Current,
}

impl From<&OperatingPoint> for OperatingPointGuess {
    fn from(point: &OperatingPoint) -> Self {
        Self {
            source_voltage: point.source_voltage,
            device_temperature: point.device_temperature,
            drain_current_x: point.drain_current_x,
            drain_current_y: point.drain_current_y,
        }
    }
}

#[derive(Clone, Copy)]
struct OperatingPoint {
    drain_current_x: Current,
    drain_current_y: Current,
    source_voltage: Voltage,
    device_temperature: Temperature,
    static_power: Power,
    solver: SolverDiagnostics,
}

#[derive(Clone, Copy)]
enum SourceNodeEquation {
    DcResistive,
    TransientBackwardEuler {
        previous_source_voltage: Voltage,
        time_step: Time,
    },
}

fn solve_operating_point(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
    gate_x: Voltage,
    gate_y: Voltage,
    guess: Option<OperatingPointGuess>,
    source_equation: SourceNodeEquation,
    context: &str,
) -> Result<OperatingPoint, SquaresistorCompactError> {
    if is_direct_mode(packet, control, source_equation) {
        return solve_direct_operating_point(packet, gate_x, gate_y, control);
    }

    let mut source_voltage = guess.map_or(Voltage::zero(), |guess| guess.source_voltage);
    let mut device_temperature =
        guess.map_or(packet.ambient_temperature, |guess| guess.device_temperature);
    let mut drain_current_x = guess.map_or(Current::zero(), |guess| guess.drain_current_x);
    let mut drain_current_y = guess.map_or(Current::zero(), |guess| guess.drain_current_y);
    let damping = packet.solver.damping.value();
    let mut last_residual = Ratio::zero();

    for iteration in 1..=packet.solver.max_iterations {
        let mut next = evaluate_currents(
            packet,
            gate_x,
            gate_y,
            source_voltage,
            device_temperature,
            source_equation,
        )?;
        let used_source_bisection = requires_source_bisection(
            packet,
            gate_x,
            gate_y,
            source_voltage,
            device_temperature,
            source_equation,
            &next,
        )?;
        if used_source_bisection {
            next = solve_source_bisection(
                packet,
                gate_x,
                gate_y,
                device_temperature,
                source_equation,
            )?;
        }
        let residual = normalized_residual(
            source_voltage,
            next.source_voltage,
            device_temperature,
            next.device_temperature,
            drain_current_x,
            next.drain_current_x,
            drain_current_y,
            next.drain_current_y,
        )?;
        last_residual = residual;
        if residual.value() <= packet.solver.operating_point_tolerance.value()
            && (drain_current_x.amperes() - next.drain_current_x.amperes()).abs()
                <= packet.solver.current_tolerance.amperes()
            && (drain_current_y.amperes() - next.drain_current_y.amperes()).abs()
                <= packet.solver.current_tolerance.amperes()
        {
            return Ok(OperatingPoint {
                drain_current_x: next.drain_current_x,
                drain_current_y: next.drain_current_y,
                source_voltage: next.source_voltage,
                device_temperature: next.device_temperature,
                static_power: next.static_power,
                solver: SolverDiagnostics {
                    iterations: iteration,
                    residual,
                    converged: true,
                },
            });
        }
        source_voltage = if used_source_bisection {
            next.source_voltage
        } else {
            Voltage::try_from(mix(
                source_voltage.volts(),
                next.source_voltage.volts(),
                damping,
            ))?
        };
        device_temperature = Temperature::try_from(mix(
            device_temperature.kelvin(),
            next.device_temperature.kelvin(),
            damping,
        ))?;
        drain_current_x = if used_source_bisection {
            next.drain_current_x
        } else {
            Current::try_from(mix(
                drain_current_x.amperes(),
                next.drain_current_x.amperes(),
                damping,
            ))?
        };
        drain_current_y = if used_source_bisection {
            next.drain_current_y
        } else {
            Current::try_from(mix(
                drain_current_y.amperes(),
                next.drain_current_y.amperes(),
                damping,
            ))?
        };
    }

    Err(SquaresistorCompactError::NonConvergence {
        context: context.to_owned(),
        iterations: packet.solver.max_iterations,
        residual: last_residual.value(),
    })
}

#[derive(Clone, Copy)]
struct EvaluatedPoint {
    drain_current_x: Current,
    drain_current_y: Current,
    source_voltage: Voltage,
    device_temperature: Temperature,
    static_power: Power,
}

fn evaluate_currents(
    packet: &SquaresistorParameterPacket,
    gate_x: Voltage,
    gate_y: Voltage,
    source_voltage: Voltage,
    device_temperature: Temperature,
    source_equation: SourceNodeEquation,
) -> Result<EvaluatedPoint, SquaresistorCompactError> {
    let gate_x_effective = Voltage::try_from(
        gate_x.volts() - source_voltage.volts()
            + packet.static_coupling.gate_x_from_y.value()
                * (gate_y.volts() - packet.voltage_levels.gate_y_low.volts())
            + packet.static_coupling.body_to_x.value() * packet.body_bias.volts(),
    )?;
    let gate_y_effective = Voltage::try_from(
        gate_y.volts() - source_voltage.volts()
            + packet.static_coupling.gate_y_from_x.value()
                * (gate_x.volts() - packet.voltage_levels.gate_x_low.volts())
            + packet.static_coupling.body_to_y.value() * packet.body_bias.volts(),
    )?;
    let drain_x_source =
        Voltage::try_from(packet.loads.drain_x_supply.volts() - source_voltage.volts())?;
    let drain_y_source =
        Voltage::try_from(packet.loads.drain_y_supply.volts() - source_voltage.volts())?;
    let drain_current_x = solve_owner_channel(
        &packet.channel_x,
        gate_x_effective,
        drain_x_source,
        device_temperature,
        &packet.solver,
    )?;
    let drain_current_y = solve_owner_channel(
        &packet.channel_y,
        gate_y_effective,
        drain_y_source,
        device_temperature,
        &packet.solver,
    )?;
    let total_channel_current =
        Current::try_from(drain_current_x.amperes() + drain_current_y.amperes())?;
    let source_target = source_voltage_target(
        &packet.shared_source,
        total_channel_current,
        source_equation,
        packet
            .loads
            .drain_x_supply
            .volts()
            .max(packet.loads.drain_y_supply.volts()),
    )?;
    let channel_power_x = positive_power(drain_x_source.volts(), drain_current_x.amperes())?;
    let channel_power_y = positive_power(drain_y_source.volts(), drain_current_y.amperes())?;
    let power_total = Power::try_from(channel_power_x.watts() + channel_power_y.watts())?;
    let device_temperature = Temperature::try_from(
        packet.ambient_temperature.kelvin()
            + packet.thermal_coupling.resistance.kelvin_per_watt() * power_total.watts(),
    )?;
    let static_power = positive_power(
        packet.loads.drain_x_supply.volts(),
        drain_current_x.amperes(),
    )?;
    let static_power = Power::try_from(
        static_power.watts()
            + positive_power(
                packet.loads.drain_y_supply.volts(),
                drain_current_y.amperes(),
            )?
            .watts(),
    )?;
    Ok(EvaluatedPoint {
        drain_current_x,
        drain_current_y,
        source_voltage: source_target,
        device_temperature,
        static_power,
    })
}

fn requires_source_bisection(
    packet: &SquaresistorParameterPacket,
    gate_x: Voltage,
    gate_y: Voltage,
    source_voltage: Voltage,
    device_temperature: Temperature,
    source_equation: SourceNodeEquation,
    point: &EvaluatedPoint,
) -> Result<bool, SquaresistorCompactError> {
    let resistance = packet.shared_source.resistance.ohms();
    if resistance == 0.0 {
        return Ok(false);
    }
    let maximum_source_voltage = packet
        .loads
        .drain_x_supply
        .volts()
        .max(packet.loads.drain_y_supply.volts());
    let probe_delta = packet.solver.derivative_delta.volts();
    let probe_voltage = if source_voltage.volts() + probe_delta <= maximum_source_voltage {
        source_voltage.volts() + probe_delta
    } else {
        (source_voltage.volts() - probe_delta).max(0.0)
    };
    if probe_voltage.to_bits() == source_voltage.volts().to_bits() {
        return Ok(false);
    }
    let probe = evaluate_currents(
        packet,
        gate_x,
        gate_y,
        Voltage::try_from(probe_voltage)?,
        device_temperature,
        source_equation,
    )?;
    let point_current = point.drain_current_x.amperes() + point.drain_current_y.amperes();
    let probe_current = probe.drain_current_x.amperes() + probe.drain_current_y.amperes();
    let current_slope =
        ((probe_current - point_current) / (probe_voltage - source_voltage.volts())).abs();
    let resistance_weight = match source_equation {
        SourceNodeEquation::DcResistive => resistance,
        SourceNodeEquation::TransientBackwardEuler { time_step, .. } => {
            let storage_ratio =
                resistance * packet.shared_source.capacitance.farads() / time_step.seconds();
            if storage_ratio.is_finite() {
                resistance / (1.0 + storage_ratio)
            } else {
                time_step.seconds() / packet.shared_source.capacitance.farads()
            }
        }
    };
    let fixed_point_gain = resistance_weight * current_slope;
    let target_was_bounded =
        point.source_voltage.volts() >= maximum_source_voltage && point_current > 0.0;
    Ok(target_was_bounded || !fixed_point_gain.is_finite() || fixed_point_gain >= 1.0)
}

fn solve_source_bisection(
    packet: &SquaresistorParameterPacket,
    gate_x: Voltage,
    gate_y: Voltage,
    device_temperature: Temperature,
    source_equation: SourceNodeEquation,
) -> Result<EvaluatedPoint, SquaresistorCompactError> {
    let resistance = packet.shared_source.resistance.ohms();
    let mut bisection_packet = packet.clone();
    bisection_packet.solver.current_tolerance = Current::try_from(
        (packet.solver.current_tolerance.amperes()
            * packet.solver.operating_point_tolerance.value())
        .max(f64::MIN_POSITIVE),
    )?;
    bisection_packet.solver.series_iterations = bisection_packet.solver.series_iterations.max(256);
    let mut low = 0.0_f64;
    let mut high = packet
        .loads
        .drain_x_supply
        .volts()
        .max(packet.loads.drain_y_supply.volts());
    let mut best = evaluate_currents(
        &bisection_packet,
        gate_x,
        gate_y,
        Voltage::try_from(high)?,
        device_temperature,
        source_equation,
    )?;

    for _ in 0..128 {
        let midpoint = 0.5 * (low + high);
        let mut evaluated = evaluate_currents(
            &bisection_packet,
            gate_x,
            gate_y,
            Voltage::try_from(midpoint)?,
            device_temperature,
            source_equation,
        )?;
        evaluated.source_voltage = Voltage::try_from(midpoint)?;
        let channel_current =
            evaluated.drain_current_x.amperes() + evaluated.drain_current_y.amperes();
        let branch_current = source_branch_current(midpoint, resistance, packet, source_equation);
        let residual = channel_current - branch_current;
        best = evaluated;
        let kcl_scale = channel_current.abs().max(branch_current.abs());
        let kcl_tolerance = packet.solver.operating_point_tolerance.value();
        if kcl_scale == 0.0 || residual.abs() / kcl_scale <= kcl_tolerance {
            return Ok(best);
        }
        if midpoint.to_bits() == low.to_bits() || midpoint.to_bits() == high.to_bits() {
            break;
        }
        if residual > 0.0 {
            low = midpoint;
        } else {
            high = midpoint;
        }
    }
    let best_channel_current = best.drain_current_x.amperes() + best.drain_current_y.amperes();
    let best_branch_current = source_branch_current(
        best.source_voltage.volts(),
        resistance,
        packet,
        source_equation,
    );
    let best_scale = best_channel_current.abs().max(best_branch_current.abs());
    Err(SquaresistorCompactError::NonConvergence {
        context: "shared-source KCL bisection".to_owned(),
        iterations: 128,
        residual: if best_scale == 0.0 {
            0.0
        } else {
            (best_channel_current - best_branch_current).abs() / best_scale
        },
    })
}

fn source_branch_current(
    source_voltage: f64,
    resistance: f64,
    packet: &SquaresistorParameterPacket,
    source_equation: SourceNodeEquation,
) -> f64 {
    let resistive_current = source_voltage / resistance;
    match source_equation {
        SourceNodeEquation::DcResistive => resistive_current,
        SourceNodeEquation::TransientBackwardEuler {
            previous_source_voltage,
            time_step,
        } => {
            packet.shared_source.capacitance.farads()
                * (source_voltage - previous_source_voltage.volts())
                / time_step.seconds()
                + resistive_current
        }
    }
}

fn source_voltage_target(
    shared_source: &SharedSourceParameters,
    total_channel_current: Current,
    source_equation: SourceNodeEquation,
    maximum_source_voltage: f64,
) -> Result<Voltage, SquaresistorCompactError> {
    let resistance = shared_source.resistance.ohms();
    let capacitance = shared_source.capacitance.farads();
    match source_equation {
        SourceNodeEquation::DcResistive => resistive_source_voltage_target(
            resistance,
            total_channel_current,
            maximum_source_voltage,
        ),
        SourceNodeEquation::TransientBackwardEuler {
            previous_source_voltage,
            time_step,
        } => {
            if capacitance == 0.0 {
                resistive_source_voltage_target(
                    resistance,
                    total_channel_current,
                    maximum_source_voltage,
                )
            } else if resistance == 0.0 {
                Ok(Voltage::zero())
            } else {
                let time_step = time_step.seconds();
                let storage_ratio = resistance * capacitance / time_step;
                let upper_bound = maximum_source_voltage.max(previous_source_voltage.volts());
                let source_target = if storage_ratio.is_finite() {
                    let denominator = 1.0 + storage_ratio;
                    let channel_contribution = bounded_nonnegative_product(
                        resistance / denominator,
                        total_channel_current.amperes(),
                        upper_bound,
                    );
                    let stored_contribution =
                        storage_ratio / denominator * previous_source_voltage.volts();
                    (channel_contribution + stored_contribution).min(upper_bound)
                } else {
                    let channel_contribution = bounded_nonnegative_product(
                        time_step / capacitance,
                        total_channel_current.amperes(),
                        upper_bound,
                    );
                    (channel_contribution + previous_source_voltage.volts()).min(upper_bound)
                };
                Voltage::try_from(source_target)
            }
        }
    }
}

fn resistive_source_voltage_target(
    resistance: f64,
    total_channel_current: Current,
    maximum_source_voltage: f64,
) -> Result<Voltage, SquaresistorCompactError> {
    if resistance == 0.0 {
        Ok(Voltage::zero())
    } else {
        Voltage::try_from(bounded_nonnegative_product(
            resistance,
            total_channel_current.amperes(),
            maximum_source_voltage,
        ))
    }
}

fn bounded_nonnegative_product(left: f64, right: f64, upper_bound: f64) -> f64 {
    if left == 0.0 || right == 0.0 {
        0.0
    } else if left > upper_bound / right {
        upper_bound
    } else {
        left * right
    }
}

fn positive_time_interval(
    current_time: f64,
    previous_time: f64,
) -> Result<f64, SquaresistorCompactError> {
    let interval = current_time - previous_time;
    if interval.is_finite() && interval > 0.0 {
        Ok(interval)
    } else {
        Err(invalid_parameter(
            "transient time history",
            "sample timestamps must increase strictly",
        ))
    }
}

fn solve_direct_operating_point(
    packet: &SquaresistorParameterPacket,
    gate_x: Voltage,
    gate_y: Voltage,
    _control: SquaresistorControlMode,
) -> Result<OperatingPoint, SquaresistorCompactError> {
    let drain_current_x = solve_owner_channel(
        &packet.channel_x,
        gate_x,
        packet.loads.drain_x_supply,
        packet.ambient_temperature,
        &packet.solver,
    )?;
    let drain_current_y = solve_owner_channel(
        &packet.channel_y,
        gate_y,
        packet.loads.drain_y_supply,
        packet.ambient_temperature,
        &packet.solver,
    )?;
    let static_power = Power::try_from(
        packet.loads.drain_x_supply.volts() * drain_current_x.amperes()
            + packet.loads.drain_y_supply.volts() * drain_current_y.amperes(),
    )?;
    Ok(OperatingPoint {
        drain_current_x,
        drain_current_y,
        source_voltage: Voltage::zero(),
        device_temperature: packet.ambient_temperature,
        static_power,
        solver: SolverDiagnostics {
            iterations: 1,
            residual: Ratio::zero(),
            converged: true,
        },
    })
}

fn solve_owner_channel(
    channel: &AlphaPowerChannelParameters,
    gate_source_voltage: Voltage,
    drain_source_voltage: Voltage,
    device_temperature: Temperature,
    solver: &SolverSettings,
) -> Result<Current, SquaresistorCompactError> {
    let unclamped_current = intrinsic_owner_current(
        channel,
        gate_source_voltage,
        drain_source_voltage,
        device_temperature,
    )?;
    let series_total =
        channel.source_series_resistance.ohms() + channel.drain_series_resistance.ohms();
    if series_total <= FLOAT_FLOOR || unclamped_current.amperes() <= FLOAT_FLOOR {
        return Ok(unclamped_current);
    }
    let mut low = 0.0_f64;
    let mut high = unclamped_current.amperes();
    for _ in 0..solver.series_iterations {
        let current = 0.5 * (low + high);
        let internal_vgs = Voltage::try_from(
            gate_source_voltage.volts() - current * channel.source_series_resistance.ohms(),
        )?;
        let internal_vds =
            Voltage::try_from(drain_source_voltage.volts() - current * series_total)?;
        let evaluated =
            intrinsic_owner_current(channel, internal_vgs, internal_vds, device_temperature)?;
        if evaluated.amperes() > current {
            low = current;
        } else {
            high = current;
        }
        if (high - low).abs() <= solver.current_tolerance.amperes() {
            break;
        }
    }
    Current::try_from(0.5 * (low + high))
}

fn intrinsic_owner_current(
    channel: &AlphaPowerChannelParameters,
    gate_source_voltage: Voltage,
    drain_source_voltage: Voltage,
    device_temperature: Temperature,
) -> Result<Current, SquaresistorCompactError> {
    let temperature = device_temperature.kelvin();
    let nominal_temperature = channel.nominal_temperature.kelvin();
    let threshold = channel.threshold_voltage.volts()
        + channel.threshold_temperature_coefficient.volts_per_kelvin()
            * (temperature - nominal_temperature);
    let v_ds = drain_source_voltage.volts().max(0.0);
    let v_gs = gate_source_voltage.volts();
    let thermal_voltage =
        channel.subthreshold_slope_factor.value() * THERMAL_VOLTAGE_PER_KELVIN * temperature;
    let sub_gate = v_gs.min(threshold);
    let subthreshold = channel.off_current.amperes()
        * (sub_gate / thermal_voltage.max(FLOAT_FLOOR)).exp()
        * (1.0 - (-v_ds / thermal_voltage.max(FLOAT_FLOOR)).exp());
    let overdrive = (v_gs - threshold).max(0.0);
    let exponent = channel.above_threshold_exponent.value();
    let channel_term = overdrive.powf(exponent) - (overdrive - v_ds).max(0.0).powf(exponent);
    let drive_scale =
        (nominal_temperature / temperature).powf(channel.drive_temperature_exponent.value());
    let above_threshold = channel.drive_coefficient.amperes_per_volt_alpha()
        * drive_scale
        * channel_term.max(0.0)
        * (1.0 + channel.channel_length_modulation.per_volt() * v_ds);
    Current::try_from((subthreshold + above_threshold).max(0.0))
}

#[derive(Clone, Copy)]
enum Axis {
    X,
    Y,
}

#[derive(Clone, Copy)]
struct TerminalCharges {
    gate_x: Charge,
    gate_y: Charge,
    drain_x: Charge,
    drain_y: Charge,
    shared_source: Charge,
}

fn terminal_charges(
    packet: &SquaresistorParameterPacket,
    gate_x: Voltage,
    gate_y: Voltage,
    point: &OperatingPoint,
) -> Result<TerminalCharges, SquaresistorCompactError> {
    let gate_x_source = gate_x.volts() - point.source_voltage.volts();
    let gate_y_source = gate_y.volts() - point.source_voltage.volts();
    let gate_x_drain = gate_x.volts() - packet.loads.drain_x_supply.volts();
    let gate_y_drain = gate_y.volts() - packet.loads.drain_y_supply.volts();
    let drain_x_source = packet.loads.drain_x_supply.volts() - point.source_voltage.volts();
    let drain_y_source = packet.loads.drain_y_supply.volts() - point.source_voltage.volts();
    let q_gate_x = (packet.channel_x.input_capacitance.farads()
        + packet.capacitive_coupling.c_xx.farads())
        * gate_x_source
        + packet.capacitive_coupling.c_xy.farads() * gate_y_source
        + packet.channel_x.miller_capacitance.farads() * gate_x_drain;
    let q_gate_y = (packet.channel_y.input_capacitance.farads()
        + packet.capacitive_coupling.c_yy.farads())
        * gate_y_source
        + packet.capacitive_coupling.c_yx.farads() * gate_x_source
        + packet.channel_y.miller_capacitance.farads() * gate_y_drain;
    let q_drain_x = (packet.channel_x.output_capacitance.farads()
        + packet.loads.drain_x_load_capacitance.farads())
        * drain_x_source
        + packet.channel_x.miller_capacitance.farads()
            * (packet.loads.drain_x_supply.volts() - gate_x.volts());
    let q_drain_y = (packet.channel_y.output_capacitance.farads()
        + packet.loads.drain_y_load_capacitance.farads())
        * drain_y_source
        + packet.channel_y.miller_capacitance.farads()
            * (packet.loads.drain_y_supply.volts() - gate_y.volts());
    Ok(TerminalCharges {
        gate_x: Charge::try_from(q_gate_x)?,
        gate_y: Charge::try_from(q_gate_y)?,
        drain_x: Charge::try_from(q_drain_x)?,
        drain_y: Charge::try_from(q_drain_y)?,
        shared_source: Charge::try_from(
            packet.shared_source.capacitance.farads() * point.source_voltage.volts(),
        )?,
    })
}

#[derive(Clone, Copy)]
struct TerminalCurrents {
    gate_x_displacement: Current,
    gate_y_displacement: Current,
    drain_x_displacement: Current,
    drain_y_displacement: Current,
    shared_source_displacement: Current,
}

impl TerminalCurrents {
    fn from_charge_delta(
        previous: TerminalCharges,
        current: TerminalCharges,
        delta_t: f64,
    ) -> Result<Self, SquaresistorCompactError> {
        Ok(Self {
            gate_x_displacement: Current::try_from(
                (current.gate_x.coulombs() - previous.gate_x.coulombs()) / delta_t,
            )?,
            gate_y_displacement: Current::try_from(
                (current.gate_y.coulombs() - previous.gate_y.coulombs()) / delta_t,
            )?,
            drain_x_displacement: Current::try_from(
                (current.drain_x.coulombs() - previous.drain_x.coulombs()) / delta_t,
            )?,
            drain_y_displacement: Current::try_from(
                (current.drain_y.coulombs() - previous.drain_y.coulombs()) / delta_t,
            )?,
            shared_source_displacement: Current::try_from(
                (current.shared_source.coulombs() - previous.shared_source.coulombs()) / delta_t,
            )?,
        })
    }

    #[must_use]
    fn zero() -> Self {
        Self {
            gate_x_displacement: Current::zero(),
            gate_y_displacement: Current::zero(),
            drain_x_displacement: Current::zero(),
            drain_y_displacement: Current::zero(),
            shared_source_displacement: Current::zero(),
        }
    }
}

fn gate_voltages_at(
    packet: &SquaresistorParameterPacket,
    transition: SquaresistorTransition,
    time_seconds: f64,
) -> Result<(Voltage, Voltage), SquaresistorCompactError> {
    let (x_from, y_from) = packet.voltage_levels.voltages_for_state(transition.from);
    let (x_to, y_to) = packet.voltage_levels.voltages_for_state(transition.to);
    let x_changes = transition.x_changes();
    let y_changes = transition.y_changes();
    let precharge = packet.timing.precharge.seconds();
    let skew = packet.timing.skew.seconds();
    let slew = packet.timing.slew.seconds();
    let x_start = if x_changes && y_changes && skew < 0.0 {
        precharge + skew.abs()
    } else {
        precharge
    };
    let y_start = if x_changes && y_changes && skew > 0.0 {
        precharge + skew.abs()
    } else {
        precharge
    };
    let gate_x = if x_changes {
        interpolate_linear(x_from.volts(), x_to.volts(), x_start, slew, time_seconds)
    } else {
        x_from.volts()
    };
    let gate_y = if y_changes {
        interpolate_linear(y_from.volts(), y_to.volts(), y_start, slew, time_seconds)
    } else {
        y_from.volts()
    };
    Ok((Voltage::try_from(gate_x)?, Voltage::try_from(gate_y)?))
}

fn classify_vector(
    drain_current_x: Current,
    drain_current_y: Current,
    thresholds: &CurrentThresholds,
) -> SquaresistorClassification {
    let x_high = drain_current_x.amperes() >= thresholds.axis_x.amperes();
    let y_high = drain_current_y.amperes() >= thresholds.axis_y.amperes();
    SquaresistorClassification {
        x_high,
        y_high,
        state: SquaresistorState::from_bits(x_high, y_high),
    }
}

fn stable_delay(
    samples: &[TransientSample],
    transition: SquaresistorTransition,
    final_state: SquaresistorState,
    axis: Axis,
    timing: &TransitionTiming,
) -> Option<Time> {
    let bit_changes = match axis {
        Axis::X => transition.x_changes(),
        Axis::Y => transition.y_changes(),
    };
    if !bit_changes {
        return None;
    }
    let final_bit = match axis {
        Axis::X => final_state.bits().0,
        Axis::Y => final_state.bits().1,
    };
    let start_time = match axis {
        Axis::X
            if transition.x_changes() && transition.y_changes() && timing.skew.seconds() < 0.0 =>
        {
            timing.precharge.seconds() + timing.skew.seconds().abs()
        }
        Axis::Y
            if transition.x_changes() && transition.y_changes() && timing.skew.seconds() > 0.0 =>
        {
            timing.precharge.seconds() + timing.skew.seconds().abs()
        }
        _ => timing.precharge.seconds(),
    };
    for (index, sample) in samples.iter().enumerate() {
        let bit = match axis {
            Axis::X => sample.classification.x_high,
            Axis::Y => sample.classification.y_high,
        };
        if bit == final_bit
            && samples[index..].iter().all(|later| match axis {
                Axis::X => later.classification.x_high == final_bit,
                Axis::Y => later.classification.y_high == final_bit,
            })
        {
            return Time::try_from((sample.time.seconds() - start_time).max(0.0)).ok();
        }
    }
    None
}

fn compute_overshoot(
    samples: &[TransientSample],
    start: Current,
    end: Current,
    axis: Axis,
) -> Result<Current, SquaresistorCompactError> {
    let baseline = start.amperes().max(end.amperes());
    let peak = samples
        .iter()
        .map(|sample| match axis {
            Axis::X => sample.total_current_x.amperes(),
            Axis::Y => sample.total_current_y.amperes(),
        })
        .fold(baseline, f64::max);
    Current::try_from((peak - baseline).max(0.0))
}

fn unchanged_axis_disturbance(
    samples: &[TransientSample],
    transition: SquaresistorTransition,
    final_current: Current,
    axis: Axis,
) -> Result<Option<Current>, SquaresistorCompactError> {
    let changed = match axis {
        Axis::X => transition.x_changes(),
        Axis::Y => transition.y_changes(),
    };
    if changed {
        return Ok(None);
    }
    let disturbance = samples
        .iter()
        .map(|sample| match axis {
            Axis::X => (sample.total_current_x.amperes() - final_current.amperes()).abs(),
            Axis::Y => (sample.total_current_y.amperes() - final_current.amperes()).abs(),
        })
        .fold(0.0_f64, f64::max);
    Ok(Some(Current::try_from(disturbance)?))
}

fn apply_control(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
) -> SquaresistorParameterPacket {
    let mut controlled = packet.clone();
    match control {
        SquaresistorControlMode::CoupledVectorDevice => {}
        SquaresistorControlMode::IndependentPair
        | SquaresistorControlMode::MatchedSeparateTransistors => {
            controlled.static_coupling = StaticCouplingParameters {
                gate_x_from_y: Ratio::zero(),
                gate_y_from_x: Ratio::zero(),
                body_to_x: Ratio::zero(),
                body_to_y: Ratio::zero(),
            };
            controlled.capacitive_coupling = CapacitiveCouplingMatrix {
                c_xx: Capacitance::zero(),
                c_xy: Capacitance::zero(),
                c_yx: Capacitance::zero(),
                c_yy: Capacitance::zero(),
            };
            controlled.shared_source = SharedSourceParameters {
                resistance: Resistance::zero(),
                capacitance: Capacitance::zero(),
            };
            controlled.thermal_coupling = ThermalCouplingParameters {
                resistance: KelvinPerWatt::zero(),
            };
        }
        SquaresistorControlMode::SharedInfrastructureNoCrossGate => {
            controlled.static_coupling.gate_x_from_y = Ratio::zero();
            controlled.static_coupling.gate_y_from_x = Ratio::zero();
            controlled.capacitive_coupling.c_xy = Capacitance::zero();
            controlled.capacitive_coupling.c_yx = Capacitance::zero();
        }
    }
    controlled
}

fn is_direct_mode(
    packet: &SquaresistorParameterPacket,
    control: SquaresistorControlMode,
    source_equation: SourceNodeEquation,
) -> bool {
    matches!(
        control,
        SquaresistorControlMode::IndependentPair
            | SquaresistorControlMode::MatchedSeparateTransistors
    ) || (packet.shared_source.resistance.ohms() == 0.0
        && matches!(source_equation, SourceNodeEquation::DcResistive)
        && packet.thermal_coupling.resistance.kelvin_per_watt() <= FLOAT_FLOOR
        && packet.static_coupling.gate_x_from_y.value().abs() <= FLOAT_FLOOR
        && packet.static_coupling.gate_y_from_x.value().abs() <= FLOAT_FLOOR
        && packet.static_coupling.body_to_x.value().abs() <= FLOAT_FLOOR
        && packet.static_coupling.body_to_y.value().abs() <= FLOAT_FLOOR)
}

fn current_abs_diff(left: Current, right: Current) -> Result<Current, SquaresistorCompactError> {
    Current::try_from((left.amperes() - right.amperes()).abs())
}

fn finite_difference(plus: f64, minus: f64, delta: f64) -> Result<f64, SquaresistorCompactError> {
    ensure_positive("finite-difference delta", delta)?;
    Ok((plus - minus) / (2.0 * delta))
}

fn positive_power(voltage: f64, current: f64) -> Result<Power, SquaresistorCompactError> {
    Power::try_from((voltage * current).max(0.0))
}

fn trapezoid_positive_work(
    voltage_left: f64,
    voltage_right: f64,
    current_left: f64,
    current_right: f64,
    delta_t: f64,
) -> f64 {
    let power_left = voltage_left * current_left;
    let power_right = voltage_right * current_right;
    0.5 * (power_left.max(0.0) + power_right.max(0.0)) * delta_t
}

fn normalized_residual(
    source_before: Voltage,
    source_after: Voltage,
    temperature_before: Temperature,
    temperature_after: Temperature,
    current_x_before: Current,
    current_x_after: Current,
    current_y_before: Current,
    current_y_after: Current,
) -> Result<Ratio, SquaresistorCompactError> {
    let source_scale = source_after.abs().volts().max(1.0);
    let temperature_scale = temperature_after.kelvin().max(1.0);
    let current_scale_x = current_x_after.amperes().abs().max(1.0e-12);
    let current_scale_y = current_y_after.amperes().abs().max(1.0e-12);
    let residual = [
        (source_after.volts() - source_before.volts()).abs() / source_scale,
        (temperature_after.kelvin() - temperature_before.kelvin()).abs() / temperature_scale,
        (current_x_after.amperes() - current_x_before.amperes()).abs() / current_scale_x,
        (current_y_after.amperes() - current_y_before.amperes()).abs() / current_scale_y,
    ]
    .into_iter()
    .fold(0.0_f64, f64::max);
    Ratio::try_from(residual)
}

fn interpolate_linear(start: f64, end: f64, ramp_start: f64, ramp_duration: f64, time: f64) -> f64 {
    if time <= ramp_start {
        start
    } else if time >= ramp_start + ramp_duration {
        end
    } else {
        let fraction = (time - ramp_start) / ramp_duration;
        start + (end - start) * fraction
    }
}

fn mix(left: f64, right: f64, weight_right: f64) -> f64 {
    left * (1.0 - weight_right) + right * weight_right
}

fn state_result(states: &[DcStateResult; 4], state: SquaresistorState) -> Option<&DcStateResult> {
    states.iter().find(|result| result.state == state)
}

fn scalar_current_by_state(states: &[DcStateResult; 4], state: SquaresistorState) -> Option<f64> {
    state_result(states, state).map(|result| result.scalar_current.amperes())
}

fn maybe_time(value: Option<Time>) -> String {
    value.map_or_else(|| "na".to_owned(), |time| format_real(time.seconds()))
}

fn maybe_current(value: Option<Current>) -> String {
    value.map_or_else(|| "na".to_owned(), |current| format_real(current.amperes()))
}

fn format_real(value: f64) -> String {
    let normalized = if value == -0.0 { 0.0 } else { value };
    format!("{normalized:.12e}")
}

fn encode_value(value: &str) -> String {
    value.replace('\n', "\\n").replace('\r', "\\r")
}

fn count_to_f64(value: usize) -> Result<f64, SquaresistorCompactError> {
    Ok(f64::from(u32::try_from(value).map_err(|_| {
        invalid_parameter("count_to_f64", "value exceeds u32")
    })?))
}

fn ensure_finite(quantity: &'static str, value: f64) -> Result<(), SquaresistorCompactError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(SquaresistorCompactError::InvalidUnit {
            quantity,
            value,
            expectation: "a finite IEEE-754 value",
        })
    }
}

fn ensure_nonnegative(
    quantity: impl Into<String>,
    value: f64,
) -> Result<(), SquaresistorCompactError> {
    ensure_finite("unit", value)?;
    if value < 0.0 {
        Err(invalid_parameter(&quantity.into(), "must be nonnegative"))
    } else {
        Ok(())
    }
}

fn ensure_positive(
    quantity: impl Into<String>,
    value: f64,
) -> Result<(), SquaresistorCompactError> {
    ensure_finite("unit", value)?;
    if value <= 0.0 {
        Err(invalid_parameter(&quantity.into(), "must be positive"))
    } else {
        Ok(())
    }
}

fn invalid_parameter(parameter: &str, reason: &str) -> SquaresistorCompactError {
    SquaresistorCompactError::InvalidParameter {
        parameter: parameter.to_owned(),
        reason: reason.to_owned(),
    }
}

fn collect_array<T, E, const N: usize>(items: [Result<T, E>; N]) -> Result<[T; N], E> {
    let mut values: Vec<T> = Vec::with_capacity(N);
    for item in items {
        values.push(item?);
    }
    values
        .try_into()
        .map_err(|_| unreachable!("array length is fixed"))
}

fn synthetic_balanced_packet() -> SquaresistorParameterPacket {
    SquaresistorParameterPacket {
        profile_id: "synthetic-balanced".to_owned(),
        profile_summary:
            "Synthetic balanced packet with mild direct and shared coupling; not representative silicon"
                .to_owned(),
        provenance_note:
            "synthetic deterministic fixture; chosen only to exercise WP-SQ-062 controls".to_owned(),
        synthetic: true,
        channel_x: synthetic_balanced_channel_x(),
        channel_y: synthetic_balanced_channel_x(),
        static_coupling: StaticCouplingParameters {
            gate_x_from_y: ratio(0.045),
            gate_y_from_x: ratio(0.045),
            body_to_x: ratio(0.018),
            body_to_y: ratio(0.018),
        },
        capacitive_coupling: CapacitiveCouplingMatrix {
            c_xx: capacitance(0.024e-15),
            c_xy: capacitance(0.008e-15),
            c_yx: capacitance(0.008e-15),
            c_yy: capacitance(0.024e-15),
        },
        shared_source: SharedSourceParameters {
            resistance: resistance(90.0),
            capacitance: capacitance(0.060e-15),
        },
        thermal_coupling: ThermalCouplingParameters {
            resistance: kelvin_per_watt(4_800.0),
        },
        loads: DrainLoadParameters {
            drain_x_supply: voltage(0.75),
            drain_y_supply: voltage(0.75),
            drain_x_load_capacitance: capacitance(0.090e-15),
            drain_y_load_capacitance: capacitance(0.090e-15),
        },
        voltage_levels: synthetic_voltage_levels(),
        thresholds: CurrentThresholds {
            axis_x: current(62.0e-6),
            axis_y: current(62.0e-6),
        },
        ambient_temperature: temperature(300.0),
        body_bias: voltage(0.12),
        timing: synthetic_timing(),
        solver: synthetic_solver(),
    }
}

fn synthetic_asymmetric_packet() -> SquaresistorParameterPacket {
    let mut packet = synthetic_balanced_packet();
    packet.profile_id = "synthetic-asymmetric".to_owned();
    packet.profile_summary =
        "Synthetic asymmetric packet spanning channel, load, and threshold mismatch".to_owned();
    packet.channel_y = AlphaPowerChannelParameters {
        threshold_voltage: voltage(0.29),
        drive_coefficient: drive_coefficient(4.5e-4),
        off_current: current(4.0e-13),
        input_capacitance: capacitance(0.170e-15),
        output_capacitance: capacitance(0.095e-15),
        miller_capacitance: capacitance(0.029e-15),
        source_series_resistance: resistance(126.0),
        drain_series_resistance: resistance(148.0),
        ..packet.channel_y
    };
    packet.loads.drain_y_supply = voltage(0.72);
    packet.loads.drain_y_load_capacitance = capacitance(0.115e-15);
    packet.thresholds.axis_y = current(74.0e-6);
    packet
}

fn synthetic_positive_cross_packet() -> SquaresistorParameterPacket {
    let mut packet = synthetic_balanced_packet();
    packet.profile_id = "synthetic-positive-cross".to_owned();
    packet.profile_summary =
        "Synthetic positive-signed gate and cross-capacitance coupling point".to_owned();
    packet.static_coupling.gate_x_from_y = ratio(0.09);
    packet.static_coupling.gate_y_from_x = ratio(0.07);
    packet.capacitive_coupling.c_xy = capacitance(0.016e-15);
    packet.capacitive_coupling.c_yx = capacitance(0.016e-15);
    packet
}

fn synthetic_negative_cross_packet() -> SquaresistorParameterPacket {
    let mut packet = synthetic_balanced_packet();
    packet.profile_id = "synthetic-negative-cross".to_owned();
    packet.profile_summary = "Synthetic mixed-sign gate coupling point".to_owned();
    packet.static_coupling.gate_x_from_y = ratio(-0.05);
    packet.static_coupling.gate_y_from_x = ratio(0.035);
    packet
}

fn synthetic_variation_corner_packet() -> SquaresistorParameterPacket {
    let mut packet = synthetic_asymmetric_packet();
    packet.profile_id = "synthetic-variation-corner".to_owned();
    packet.profile_summary =
        "Synthetic PVT-like corner with skew, slower slew, and stronger sharing".to_owned();
    packet.channel_x.threshold_voltage = voltage(0.335);
    packet.channel_x.drive_coefficient = drive_coefficient(3.3e-4);
    packet.channel_y.threshold_voltage = voltage(0.305);
    packet.channel_y.drive_coefficient = drive_coefficient(4.1e-4);
    packet.shared_source.resistance = resistance(132.0);
    packet.thermal_coupling.resistance = kelvin_per_watt(7_200.0);
    packet.static_coupling.body_to_x = ratio(0.026);
    packet.static_coupling.body_to_y = ratio(0.021);
    packet.loads.drain_x_supply = voltage(0.70);
    packet.loads.drain_y_supply = voltage(0.68);
    packet.loads.drain_x_load_capacitance = capacitance(0.125e-15);
    packet.loads.drain_y_load_capacitance = capacitance(0.140e-15);
    packet.ambient_temperature = temperature(330.0);
    packet.timing.slew = time(18.0e-12);
    packet.timing.skew = time(6.0e-12);
    packet.thresholds.axis_x = current(58.0e-6);
    packet.thresholds.axis_y = current(70.0e-6);
    packet
}

fn synthetic_balanced_channel_x() -> AlphaPowerChannelParameters {
    AlphaPowerChannelParameters {
        threshold_voltage: voltage(0.31),
        threshold_temperature_coefficient: volts_per_kelvin(-7.0e-4),
        off_current: current(5.0e-13),
        subthreshold_slope_factor: ratio(1.55),
        drive_coefficient: drive_coefficient(3.8e-4),
        drive_temperature_exponent: ratio(1.25),
        above_threshold_exponent: ratio(1.30),
        channel_length_modulation: inverse_voltage(0.06),
        source_series_resistance: resistance(138.0),
        drain_series_resistance: resistance(152.0),
        input_capacitance: capacitance(0.155e-15),
        output_capacitance: capacitance(0.082e-15),
        miller_capacitance: capacitance(0.028e-15),
        nominal_temperature: temperature(300.0),
    }
}

fn synthetic_voltage_levels() -> DigitalVoltageLevels {
    DigitalVoltageLevels {
        gate_x_low: voltage(0.0),
        gate_x_high: voltage(0.90),
        gate_y_low: voltage(0.0),
        gate_y_high: voltage(0.90),
    }
}

fn synthetic_timing() -> TransitionTiming {
    TransitionTiming {
        precharge: time(6.0e-12),
        slew: time(10.0e-12),
        skew: time(0.0),
        settle: time(16.0e-12),
    }
}

fn synthetic_solver() -> SolverSettings {
    SolverSettings {
        operating_point_tolerance: ratio(1.0e-9),
        current_tolerance: current(1.0e-12),
        max_iterations: 64,
        damping: ratio(0.55),
        series_iterations: 96,
        derivative_delta: voltage(1.0e-3),
        time_step: time(2.0e-12),
        max_time_steps: 64,
    }
}

fn voltage(value: f64) -> Voltage {
    Voltage::try_from(value).expect("synthetic voltage is valid")
}

fn current(value: f64) -> Current {
    Current::try_from(value).expect("synthetic current is valid")
}

fn resistance(value: f64) -> Resistance {
    Resistance::try_from(value).expect("synthetic resistance is valid")
}

fn capacitance(value: f64) -> Capacitance {
    Capacitance::try_from(value).expect("synthetic capacitance is valid")
}

fn temperature(value: f64) -> Temperature {
    Temperature::try_from(value).expect("synthetic temperature is valid")
}

fn time(value: f64) -> Time {
    Time::try_from(value).expect("synthetic time is valid")
}

fn ratio(value: f64) -> Ratio {
    Ratio::try_from(value).expect("synthetic ratio is valid")
}

fn inverse_voltage(value: f64) -> InverseVoltage {
    InverseVoltage::try_from(value).expect("synthetic inverse voltage is valid")
}

fn volts_per_kelvin(value: f64) -> VoltagePerKelvin {
    VoltagePerKelvin::try_from(value).expect("synthetic voltage/K is valid")
}

fn kelvin_per_watt(value: f64) -> KelvinPerWatt {
    KelvinPerWatt::try_from(value).expect("synthetic thermal resistance is valid")
}

fn drive_coefficient(value: f64) -> AlphaPowerDriveCoefficient {
    AlphaPowerDriveCoefficient::try_from(value).expect("synthetic drive coefficient is valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transition_constructor_rejects_identity() {
        assert!(matches!(
            SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S00),
            Err(SquaresistorCompactError::TransitionIdentity)
        ));
    }

    #[test]
    fn synthetic_balanced_packet_is_valid() {
        validate_packet(&synthetic_balanced_packet()).unwrap();
    }

    #[test]
    fn negative_cross_profile_remains_valid() {
        validate_packet(&synthetic_negative_cross_packet()).unwrap();
    }
}
