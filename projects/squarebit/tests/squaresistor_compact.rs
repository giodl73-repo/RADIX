use squarebit::{
    generate_squaresistor_compact_reference_report, serialize_squaresistor_compact_report,
    simulate_scalar_collapse_control, simulate_squaresistor_vector_sweep,
    synthetic_balanced_squaresistor_packet, AlphaPowerDriveCoefficient, Capacitance, Current,
    CurrentThresholds, Energy, SquaresistorCompactError, SquaresistorControlMode,
    SquaresistorState, SquaresistorTransition, TerminalEnergy, Time, Voltage,
};
use std::convert::TryFrom;

fn state_result(
    sweep: &squarebit::SquaresistorVectorSweep,
    state: SquaresistorState,
) -> &squarebit::DcStateResult {
    sweep
        .dc
        .states
        .iter()
        .find(|result| result.state == state)
        .unwrap()
}

fn transition(
    sweep: &squarebit::SquaresistorVectorSweep,
    transition: SquaresistorTransition,
) -> &squarebit::TransitionResult {
    sweep
        .transitions
        .iter()
        .find(|result| result.transition == transition)
        .unwrap()
}

fn vector_report_entry<'a>(
    report: &'a squarebit::SquaresistorCompactReport,
    entry_id: &str,
) -> &'a squarebit::SquaresistorVectorReportEntry {
    report
        .entries
        .iter()
        .find_map(|entry| match entry {
            squarebit::SquaresistorReportEntry::Vector(vector) if vector.entry_id == entry_id => {
                Some(vector)
            }
            _ => None,
        })
        .unwrap()
}

fn entry_section<'a>(text: &'a str, entry_id: &str) -> &'a str {
    let header = format!("[entry={entry_id}]");
    let start = text.find(&header).unwrap();
    let remainder = &text[start..];
    let next_entry = remainder
        .char_indices()
        .skip(1)
        .find_map(|(index, _)| {
            remainder[index..]
                .starts_with("\n[entry=")
                .then_some(index + 1)
        })
        .unwrap_or(remainder.len());
    &remainder[..next_entry]
}

fn assert_close(left: f64, right: f64, tolerance: f64) {
    let scale = left.abs().max(right.abs()).max(1.0);
    assert!(
        (left - right).abs() <= tolerance.max(scale * tolerance),
        "left={left:.12e} right={right:.12e} tolerance={tolerance:.12e}"
    );
}

#[test]
fn balanced_packet_is_axis_symmetric() {
    let packet = synthetic_balanced_squaresistor_packet();
    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();
    let state_10 = state_result(&sweep, SquaresistorState::S10);
    let state_01 = state_result(&sweep, SquaresistorState::S01);
    let state_11 = state_result(&sweep, SquaresistorState::S11);

    assert_close(
        state_10.drain_current_x.amperes(),
        state_01.drain_current_y.amperes(),
        1.0e-12,
    );
    assert_close(
        state_10.drain_current_y.amperes(),
        state_01.drain_current_x.amperes(),
        1.0e-12,
    );
    assert_close(
        state_11.drain_current_x.amperes(),
        state_11.drain_current_y.amperes(),
        1.0e-12,
    );

    let transition_x = transition(
        &sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );
    let transition_y = transition(
        &sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S01).unwrap(),
    );
    assert_close(
        transition_x.terminal_energy.total().unwrap().joules(),
        transition_y.terminal_energy.total().unwrap().joules(),
        1.0e-18,
    );
    assert_eq!(transition_x.delay_x, transition_y.delay_y);
}

#[test]
fn zero_coupling_control_has_zero_rho_and_matches_separate_owner_pair() {
    let packet = synthetic_balanced_squaresistor_packet();
    let independent =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::IndependentPair)
            .unwrap();
    let matched = simulate_squaresistor_vector_sweep(
        &packet,
        SquaresistorControlMode::MatchedSeparateTransistors,
    )
    .unwrap();

    assert_close(independent.dc.metrics.rho_xy.value(), 0.0, 1.0e-15);
    assert_close(independent.dc.metrics.rho_yx.value(), 0.0, 1.0e-15);

    for state in SquaresistorState::ALL {
        let left = state_result(&independent, state);
        let right = state_result(&matched, state);
        assert_close(
            left.drain_current_x.amperes(),
            right.drain_current_x.amperes(),
            1.0e-12,
        );
        assert_close(
            left.drain_current_y.amperes(),
            right.drain_current_y.amperes(),
            1.0e-12,
        );
        assert_close(
            left.static_power.watts(),
            right.static_power.watts(),
            1.0e-12,
        );
    }
}

#[test]
fn control_parity_holds_for_the_full_zero_coupling_transient_suite() {
    let packet = synthetic_balanced_squaresistor_packet();
    let independent =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::IndependentPair)
            .unwrap();
    let matched = simulate_squaresistor_vector_sweep(
        &packet,
        SquaresistorControlMode::MatchedSeparateTransistors,
    )
    .unwrap();

    for (left, right) in independent.transitions.iter().zip(&matched.transitions) {
        assert_eq!(left.transition, right.transition);
        assert_eq!(left.samples.len(), right.samples.len());
        assert_close(
            left.terminal_energy.total().unwrap().joules(),
            right.terminal_energy.total().unwrap().joules(),
            1.0e-18,
        );
        for (left_sample, right_sample) in left.samples.iter().zip(&right.samples) {
            assert_close(
                left_sample.total_current_x.amperes(),
                right_sample.total_current_x.amperes(),
                1.0e-12,
            );
            assert_close(
                left_sample.total_current_y.amperes(),
                right_sample.total_current_y.amperes(),
                1.0e-12,
            );
            assert_eq!(left_sample.classification, right_sample.classification);
        }
    }
}

#[test]
fn direct_cross_disturbance_increases_monotonically_in_the_positive_fixture() {
    let mut base = synthetic_balanced_squaresistor_packet();
    base.shared_source.resistance = squarebit::Resistance::try_from(0.0).unwrap();
    base.shared_source.capacitance = Capacitance::try_from(0.0).unwrap();
    base.thermal_coupling.resistance = squarebit::KelvinPerWatt::try_from(0.0).unwrap();
    base.static_coupling.body_to_x = squarebit::Ratio::try_from(0.0).unwrap();
    base.static_coupling.body_to_y = squarebit::Ratio::try_from(0.0).unwrap();
    base.capacitive_coupling.c_xy = Capacitance::try_from(0.0).unwrap();
    base.capacitive_coupling.c_yx = Capacitance::try_from(0.0).unwrap();

    let mut low = base.clone();
    low.static_coupling.gate_x_from_y = squarebit::Ratio::try_from(0.02).unwrap();
    low.static_coupling.gate_y_from_x = squarebit::Ratio::try_from(0.02).unwrap();
    let low =
        simulate_squaresistor_vector_sweep(&low, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    let mut medium = base.clone();
    medium.static_coupling.gate_x_from_y = squarebit::Ratio::try_from(0.05).unwrap();
    medium.static_coupling.gate_y_from_x = squarebit::Ratio::try_from(0.05).unwrap();
    let medium =
        simulate_squaresistor_vector_sweep(&medium, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    let mut high = base;
    high.static_coupling.gate_x_from_y = squarebit::Ratio::try_from(0.08).unwrap();
    high.static_coupling.gate_y_from_x = squarebit::Ratio::try_from(0.08).unwrap();
    let high =
        simulate_squaresistor_vector_sweep(&high, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    assert!(
        low.dc.metrics.cross_x_with_y_high.amperes()
            < medium.dc.metrics.cross_x_with_y_high.amperes()
    );
    assert!(
        medium.dc.metrics.cross_x_with_y_high.amperes()
            < high.dc.metrics.cross_x_with_y_high.amperes()
    );
    assert!(low.dc.metrics.rho_xy.value() < medium.dc.metrics.rho_xy.value());
    assert!(medium.dc.metrics.rho_xy.value() < high.dc.metrics.rho_xy.value());
}

#[test]
fn balanced_sweep_is_finite_and_unit_wrappers_reject_invalid_values() {
    assert!(Voltage::try_from(f64::NAN).is_err());
    assert!(Capacitance::try_from(-1.0).is_err());

    let packet = synthetic_balanced_squaresistor_packet();
    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    for state in &sweep.dc.states {
        assert!(state.drain_current_x.amperes().is_finite());
        assert!(state.drain_current_y.amperes().is_finite());
        assert!(state.static_power.watts().is_finite());
        assert!(state.device_temperature.kelvin().is_finite());
    }
    for transition in &sweep.transitions {
        assert!(transition
            .terminal_energy
            .total()
            .unwrap()
            .joules()
            .is_finite());
        assert!(transition.max_residual.value().is_finite());
        assert!(!transition.samples.is_empty());
        for sample in &transition.samples {
            assert!(sample.total_current_x.amperes().is_finite());
            assert!(sample.total_current_y.amperes().is_finite());
            assert!(sample.scalar_current.amperes().is_finite());
        }
    }
}

#[test]
fn scalar_collapse_stays_negative_and_merges_the_one_hot_states() {
    let packet = synthetic_balanced_squaresistor_packet();
    let collapse = simulate_scalar_collapse_control(&packet).unwrap();

    assert!(!collapse.supports_vector_contract);
    assert!(collapse.indistinguishable_01_10);
    assert_eq!(
        collapse.ordered_states_by_scalar_current,
        [
            SquaresistorState::S00,
            SquaresistorState::S10,
            SquaresistorState::S01,
            SquaresistorState::S11,
        ]
    );
}

#[test]
fn full_vector_sweep_retains_all_states_and_transitions() {
    let packet = synthetic_balanced_squaresistor_packet();
    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    assert_eq!(sweep.dc.states.len(), 4);
    assert_eq!(sweep.transitions.len(), 12);
    for expected in SquaresistorState::ALL {
        assert_eq!(
            state_result(&sweep, expected).classification.state,
            expected
        );
    }
    for expected in SquaresistorTransition::ALL_NONIDENTITY {
        assert_eq!(transition(&sweep, expected).transition, expected);
    }
}

#[test]
fn explicit_nonconvergence_is_reported() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.solver.max_iterations = 1;
    let outcome =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice);
    assert!(matches!(
        outcome,
        Err(SquaresistorCompactError::NonConvergence { .. })
    ));
}

#[test]
fn invalid_capacitance_and_threshold_packets_fail_closed() {
    let mut invalid_capacitance = synthetic_balanced_squaresistor_packet();
    invalid_capacitance.capacitive_coupling.c_xy = Capacitance::try_from(9.0e-17).unwrap();
    invalid_capacitance.capacitive_coupling.c_yx = Capacitance::try_from(1.0e-17).unwrap();
    assert!(matches!(
        simulate_squaresistor_vector_sweep(
            &invalid_capacitance,
            SquaresistorControlMode::CoupledVectorDevice
        ),
        Err(SquaresistorCompactError::InvalidCapacitanceMatrix { .. })
    ));

    let mut invalid_thresholds = synthetic_balanced_squaresistor_packet();
    invalid_thresholds.thresholds = CurrentThresholds {
        axis_x: Current::try_from(0.0).unwrap(),
        axis_y: Current::try_from(6.2e-5).unwrap(),
    };
    assert!(matches!(
        simulate_squaresistor_vector_sweep(
            &invalid_thresholds,
            SquaresistorControlMode::CoupledVectorDevice
        ),
        Err(SquaresistorCompactError::InvalidParameter { .. })
    ));
}

#[test]
fn report_serialization_is_deterministic_and_provenance_bearing() {
    let report = generate_squaresistor_compact_reference_report().unwrap();
    let first = serialize_squaresistor_compact_report(&report).unwrap();
    let second = serialize_squaresistor_compact_report(&report).unwrap();
    assert_eq!(first, second);
    assert!(first.starts_with("schema=squarebit-squaresistor-compact-v1\n"));
    assert!(first.contains("\nwave_id=WP-SQ-062\n"));
    assert!(first.contains("\ndevice_wave_id=WP-SQ-061\n"));
    assert!(first.contains("\nsynthetic_notice="));
    assert!(first.contains("\n[entry=synthetic-balanced-coupled]\n"));
    assert!(!first.contains('\r'));
}

#[test]
fn control_report_entries_use_effective_packets_in_entries_and_serialization() {
    let report = generate_squaresistor_compact_reference_report().unwrap();
    let independent = vector_report_entry(&report, "synthetic-balanced-independent-pair");
    let shared = vector_report_entry(&report, "synthetic-balanced-shared-no-cross-gate");
    let matched = vector_report_entry(&report, "synthetic-balanced-matched-separate");

    assert_close(
        independent.packet.shared_source.resistance.ohms(),
        0.0,
        1.0e-18,
    );
    assert_close(
        independent.packet.shared_source.capacitance.farads(),
        0.0,
        1.0e-30,
    );
    assert_close(
        independent.packet.static_coupling.gate_x_from_y.value(),
        0.0,
        1.0e-18,
    );
    assert_close(
        independent.packet.capacitive_coupling.c_xx.farads(),
        0.0,
        1.0e-30,
    );
    assert_close(
        independent
            .packet
            .thermal_coupling
            .resistance
            .kelvin_per_watt(),
        0.0,
        1.0e-18,
    );

    assert_close(
        shared.packet.static_coupling.gate_x_from_y.value(),
        0.0,
        1.0e-18,
    );
    assert_close(
        shared.packet.static_coupling.gate_y_from_x.value(),
        0.0,
        1.0e-18,
    );
    assert_close(
        shared.packet.capacitive_coupling.c_xy.farads(),
        0.0,
        1.0e-30,
    );
    assert_close(
        shared.packet.capacitive_coupling.c_yx.farads(),
        0.0,
        1.0e-30,
    );
    assert!(shared.packet.shared_source.resistance.ohms() > 0.0);
    assert!(shared.packet.shared_source.capacitance.farads() > 0.0);
    assert!(shared.packet.capacitive_coupling.c_xx.farads() > 0.0);
    assert!(shared.packet.thermal_coupling.resistance.kelvin_per_watt() > 0.0);

    assert_close(matched.packet.shared_source.resistance.ohms(), 0.0, 1.0e-18);
    assert_close(
        matched.packet.shared_source.capacitance.farads(),
        0.0,
        1.0e-30,
    );
    assert_close(
        matched.packet.static_coupling.body_to_x.value(),
        0.0,
        1.0e-18,
    );
    assert_close(
        matched.packet.capacitive_coupling.c_yy.farads(),
        0.0,
        1.0e-30,
    );
    assert_close(
        matched.packet.thermal_coupling.resistance.kelvin_per_watt(),
        0.0,
        1.0e-18,
    );

    let text = serialize_squaresistor_compact_report(&report).unwrap();
    let independent_section = entry_section(&text, "synthetic-balanced-independent-pair");
    assert!(independent_section.contains("resistance_ohm=0.000000000000e0"));
    assert!(independent_section.contains("capacitance_F=0.000000000000e0"));
    assert!(independent_section.contains("gate_x_from_y=0.000000000000e0"));
    assert!(independent_section.contains("c_xx_F=0.000000000000e0"));
    assert!(independent_section.contains("resistance_K_per_W=0.000000000000e0"));

    let shared_section = entry_section(&text, "synthetic-balanced-shared-no-cross-gate");
    assert!(shared_section.contains("gate_x_from_y=0.000000000000e0"));
    assert!(shared_section.contains("gate_y_from_x=0.000000000000e0"));
    assert!(shared_section.contains("c_xy_F=0.000000000000e0"));
    assert!(shared_section.contains("c_yx_F=0.000000000000e0"));
    assert!(shared_section.contains("resistance_ohm=9.000000000000e1"));
    assert!(shared_section.contains("capacitance_F=6.000000000000e-17"));
    assert!(shared_section.contains("c_xx_F=2.400000000000e-17"));

    let matched_section = entry_section(&text, "synthetic-balanced-matched-separate");
    assert!(matched_section.contains("resistance_ohm=0.000000000000e0"));
    assert!(matched_section.contains("capacitance_F=0.000000000000e0"));
    assert!(matched_section.contains("body_to_x=0.000000000000e0"));
    assert!(matched_section.contains("c_yy_F=0.000000000000e0"));
    assert!(matched_section.contains("resistance_K_per_W=0.000000000000e0"));
}

#[test]
fn shared_source_capacitance_changes_transient_source_history_and_delay() {
    let mut zero_cap = synthetic_balanced_squaresistor_packet();
    zero_cap.shared_source.capacitance = Capacitance::try_from(0.0).unwrap();
    zero_cap.thresholds = CurrentThresholds {
        axis_x: Current::try_from(1.14e-4).unwrap(),
        axis_y: Current::try_from(6.2e-5).unwrap(),
    };
    let zero_cap_sweep =
        simulate_squaresistor_vector_sweep(&zero_cap, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    let mut capacitive = zero_cap.clone();
    capacitive.shared_source.capacitance = Capacitance::try_from(6.0e-13).unwrap();
    let capacitive_sweep = simulate_squaresistor_vector_sweep(
        &capacitive,
        SquaresistorControlMode::CoupledVectorDevice,
    )
    .unwrap();

    let zero_cap_transition = transition(
        &zero_cap_sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );
    let capacitive_transition = transition(
        &capacitive_sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );

    for sample in &zero_cap_transition.samples {
        assert_close(
            sample.source_voltage.volts(),
            zero_cap.shared_source.resistance.ohms()
                * (sample.conduction_current_x.amperes() + sample.conduction_current_y.amperes()),
            1.0e-12,
        );
    }

    let max_source_difference = capacitive_transition
        .samples
        .iter()
        .zip(&zero_cap_transition.samples)
        .map(|(with_cap, without_cap)| {
            (with_cap.source_voltage.volts() - without_cap.source_voltage.volts()).abs()
        })
        .fold(0.0_f64, f64::max);
    assert!(max_source_difference > 1.0e-6);
    assert_ne!(capacitive_transition.delay_x, zero_cap_transition.delay_x);
}

#[test]
fn collapsed_direct_swing_fails_explicitly() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.loads.drain_x_supply = Voltage::try_from(0.0).unwrap();
    let outcome =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice);
    assert!(matches!(
        outcome,
        Err(SquaresistorCompactError::InvalidDirectSwing { .. })
    ));
}

#[test]
fn first_displacement_interval_integrates_full_gate_energy() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.voltage_levels.gate_x_low = Voltage::try_from(0.1).unwrap();
    packet.voltage_levels.gate_y_low = Voltage::try_from(0.1).unwrap();
    packet.timing.precharge = Time::try_from(0.0).unwrap();
    packet.timing.slew = Time::try_from(1.0e-12).unwrap();
    packet.timing.skew = Time::try_from(0.0).unwrap();
    packet.timing.settle = Time::try_from(1.0e-12).unwrap();
    packet.solver.time_step = Time::try_from(2.0e-12).unwrap();

    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::IndependentPair)
            .unwrap();
    let result = transition(
        &sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );
    let effective_gate_capacitance =
        packet.channel_x.input_capacitance.farads() + packet.channel_x.miller_capacitance.farads();
    let expected_energy = 0.5
        * effective_gate_capacitance
        * (packet.voltage_levels.gate_x_high.volts().powi(2)
            - packet.voltage_levels.gate_x_low.volts().powi(2));
    let actual_energy = result.terminal_energy.gate_x.joules();

    assert!(
        (actual_energy - expected_energy).abs() <= expected_energy * 1.0e-9,
        "actual={actual_energy:.12e} expected={expected_energy:.12e}"
    );
}

#[test]
fn zero_resistance_shared_source_remains_at_ground_with_capacitance() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.shared_source.resistance = squarebit::Resistance::try_from(0.0).unwrap();
    packet.shared_source.capacitance = Capacitance::try_from(6.0e-13).unwrap();

    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    for transition in &sweep.transitions {
        for sample in &transition.samples {
            assert_close(sample.source_voltage.volts(), 0.0, 1.0e-18);
        }
    }
}

#[test]
fn shared_source_energy_excludes_drain_displacement_current() {
    let base = synthetic_balanced_squaresistor_packet();
    let base_sweep =
        simulate_squaresistor_vector_sweep(&base, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();

    let mut increased_drain_capacitance = base.clone();
    increased_drain_capacitance.loads.drain_x_load_capacitance =
        Capacitance::try_from(8.0e-13).unwrap();
    increased_drain_capacitance.loads.drain_y_load_capacitance =
        Capacitance::try_from(8.0e-13).unwrap();
    let increased_sweep = simulate_squaresistor_vector_sweep(
        &increased_drain_capacitance,
        SquaresistorControlMode::CoupledVectorDevice,
    )
    .unwrap();

    for (base_transition, increased_transition) in base_sweep
        .transitions
        .iter()
        .zip(&increased_sweep.transitions)
    {
        let base_energy = base_transition.terminal_energy.shared_source.joules();
        let increased_energy = increased_transition.terminal_energy.shared_source.joules();
        assert!(
            (base_energy - increased_energy).abs() <= base_energy.abs() * 1.0e-9 + 1.0e-30,
            "base={base_energy:.12e} increased={increased_energy:.12e}"
        );
    }
}

#[test]
fn supplied_energy_total_excludes_internal_shared_partition() {
    let packet = synthetic_balanced_squaresistor_packet();
    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();
    let result = transition(
        &sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S11).unwrap(),
    );
    let energy = result.terminal_energy;
    let supplied = energy.gate_x.joules()
        + energy.gate_y.joules()
        + energy.drain_x.joules()
        + energy.drain_y.joules();

    assert!(energy.shared_source.joules() > 0.0);
    assert_close(energy.total().unwrap().joules(), supplied, 1.0e-18);
}

#[test]
fn supplied_energy_total_rejects_overflow() {
    let energy = TerminalEnergy {
        gate_x: Energy::try_from(f64::MAX).unwrap(),
        gate_y: Energy::try_from(f64::MAX).unwrap(),
        drain_x: Energy::try_from(0.0).unwrap(),
        drain_y: Energy::try_from(0.0).unwrap(),
        shared_source: Energy::try_from(0.0).unwrap(),
    };

    assert!(energy.total().is_err());
}

#[test]
fn positive_subfloor_shared_capacitance_remains_dynamic() {
    let mut capacitive = synthetic_balanced_squaresistor_packet();
    capacitive.channel_x.drive_coefficient = AlphaPowerDriveCoefficient::try_from(1.0e-12).unwrap();
    capacitive.channel_y.drive_coefficient = AlphaPowerDriveCoefficient::try_from(1.0e-12).unwrap();
    capacitive.channel_x.off_current = Current::try_from(1.0e-18).unwrap();
    capacitive.channel_y.off_current = Current::try_from(1.0e-18).unwrap();
    capacitive.thresholds = CurrentThresholds {
        axis_x: Current::try_from(1.0e-13).unwrap(),
        axis_y: Current::try_from(1.0e-13).unwrap(),
    };
    capacitive.shared_source.resistance = squarebit::Resistance::try_from(1.0e9).unwrap();
    capacitive.shared_source.capacitance = Capacitance::try_from(5.0e-19).unwrap();
    let capacitive_sweep = simulate_squaresistor_vector_sweep(
        &capacitive,
        SquaresistorControlMode::CoupledVectorDevice,
    )
    .unwrap();

    let mut resistive = capacitive.clone();
    resistive.shared_source.capacitance = Capacitance::try_from(0.0).unwrap();
    let resistive_sweep = simulate_squaresistor_vector_sweep(
        &resistive,
        SquaresistorControlMode::CoupledVectorDevice,
    )
    .unwrap();

    let capacitive_transition = transition(
        &capacitive_sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );
    let resistive_transition = transition(
        &resistive_sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );
    let max_source_difference = capacitive_transition
        .samples
        .iter()
        .zip(&resistive_transition.samples)
        .map(|(with_cap, without_cap)| {
            (with_cap.source_voltage.volts() - without_cap.source_voltage.volts()).abs()
        })
        .fold(0.0_f64, f64::max);

    assert!(max_source_difference > 1.0e-8);
}

#[test]
fn tiny_positive_shared_resistance_does_not_collapse_to_exact_zero() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.shared_source.resistance = squarebit::Resistance::try_from(1.0e-309).unwrap();
    packet.shared_source.capacitance = Capacitance::try_from(6.0e-17).unwrap();

    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();
    let max_source_voltage = sweep
        .transitions
        .iter()
        .flat_map(|transition| &transition.samples)
        .map(|sample| sample.source_voltage.volts())
        .fold(0.0_f64, f64::max);

    assert!(max_source_voltage > 0.0);
}

#[test]
fn tiny_positive_time_steps_preserve_shared_source_kcl() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.timing.precharge = Time::try_from(1.0e-21).unwrap();
    packet.timing.slew = Time::try_from(2.0e-21).unwrap();
    packet.timing.skew = Time::try_from(0.0).unwrap();
    packet.timing.settle = Time::try_from(1.0e-21).unwrap();
    packet.solver.time_step = Time::try_from(5.0e-22).unwrap();

    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();
    let result = transition(
        &sweep,
        SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10).unwrap(),
    );

    for samples in result.samples.windows(2) {
        let previous = &samples[0];
        let current = &samples[1];
        let delta_t = current.time.seconds() - previous.time.seconds();
        let lhs = packet.shared_source.capacitance.farads()
            * (current.source_voltage.volts() - previous.source_voltage.volts())
            / delta_t
            + current.source_voltage.volts() / packet.shared_source.resistance.ohms();
        let rhs = current.conduction_current_x.amperes() + current.conduction_current_y.amperes();
        assert!(
            (lhs - rhs).abs() <= 1.0e-10,
            "lhs={lhs:.12e} rhs={rhs:.12e} dt={delta_t:.12e}"
        );
    }
}

#[test]
fn resistive_bisection_handles_dc_capacitance_and_fails_unrepresentable_roots_closed() {
    let mut representable = synthetic_balanced_squaresistor_packet();
    representable.shared_source.resistance = squarebit::Resistance::try_from(2.0e4).unwrap();
    representable.shared_source.capacitance = Capacitance::try_from(1.0e-9).unwrap();
    representable.thermal_coupling.resistance = squarebit::KelvinPerWatt::try_from(0.0).unwrap();
    let sweep = simulate_squaresistor_vector_sweep(
        &representable,
        SquaresistorControlMode::CoupledVectorDevice,
    )
    .unwrap();
    assert!(sweep
        .dc
        .states
        .iter()
        .all(|state| state.source_voltage.volts().is_finite()));

    let mut unrepresentable = representable;
    unrepresentable.shared_source.resistance = squarebit::Resistance::try_from(f64::MAX).unwrap();
    let result = simulate_squaresistor_vector_sweep(
        &unrepresentable,
        SquaresistorControlMode::CoupledVectorDevice,
    );
    assert!(matches!(
        result,
        Err(SquaresistorCompactError::NonConvergence { .. })
    ));
}

#[test]
fn kcl_bisection_handles_high_resistance_with_tiny_positive_capacitance() {
    let mut packet = synthetic_balanced_squaresistor_packet();
    packet.shared_source.resistance = squarebit::Resistance::try_from(2.0e4).unwrap();
    packet.shared_source.capacitance = Capacitance::try_from(1.0e-18).unwrap();
    packet.thermal_coupling.resistance = squarebit::KelvinPerWatt::try_from(0.0).unwrap();

    let sweep =
        simulate_squaresistor_vector_sweep(&packet, SquaresistorControlMode::CoupledVectorDevice)
            .unwrap();
    assert!(sweep.transitions.iter().all(|transition| transition
        .samples
        .iter()
        .all(|sample| sample.source_voltage.volts().is_finite())));
}
