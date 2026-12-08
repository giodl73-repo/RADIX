use squarebit::{
    analyze_squarebit_native_operators, serialize_squarebit_native_operator_report,
    synthetic_asymmetric_squaresistor_packet, synthetic_squarebit_native_operator_packet,
    Capacitance, Current, NativeAdmission, NativeOperatorInput, NativeOperatorOutput,
    OperatorImplementationKind, SquarebitNativeOperator, SquarebitNativeOperatorError,
    SquarebitNativeOperatorReference, SquarebitNativeOperatorReport, SquaresistorState,
    SquaresistorTransition, SweepDimension,
};
use std::sync::OnceLock;

fn report() -> &'static SquarebitNativeOperatorReport {
    static REPORT: OnceLock<SquarebitNativeOperatorReport> = OnceLock::new();
    REPORT.get_or_init(|| {
        analyze_squarebit_native_operators(&synthetic_squarebit_native_operator_packet())
            .expect("native-operator report should build")
    })
}

fn operator_reference(
    operator: SquarebitNativeOperator,
) -> &'static SquarebitNativeOperatorReference {
    report()
        .operators
        .iter()
        .find(|current| current.operator == operator)
        .expect("operator must exist in the report")
}

fn implementation(
    reference: &SquarebitNativeOperatorReference,
    candidate: OperatorImplementationKind,
) -> &squarebit::NativeOperatorImplementationReport {
    reference
        .implementations
        .iter()
        .find(|current| current.candidate == candidate)
        .expect("candidate must exist")
}

fn approx_ge(left: f64, right: f64) -> bool {
    left + 1.0e-18 >= right
}

fn approx_eq(left: f64, right: f64) -> bool {
    (left - right).abs() <= 1.0e-15
}

fn approx_option_ratio(left: Option<squarebit::Ratio>, right: Option<squarebit::Ratio>) -> bool {
    match (left, right) {
        (Some(left), Some(right)) => approx_eq(left.value(), right.value()),
        (None, None) => true,
        _ => false,
    }
}

#[test]
fn every_operator_truth_table_matches_declared_semantics() {
    for operator in SquarebitNativeOperator::ALL {
        let reference = operator_reference(operator);
        assert!(!reference.truth_table.is_empty(), "{}", operator.label());
        for entry in &reference.truth_table {
            assert_eq!(
                operator
                    .evaluate(&entry.input)
                    .expect("typed operator input"),
                entry.output,
                "{} input {}",
                operator.label(),
                entry.input.label()
            );
        }
    }
}

#[test]
fn every_operator_transition_ledger_is_complete_and_output_changing() {
    for operator in SquarebitNativeOperator::ALL {
        let reference = operator_reference(operator);
        assert!(
            !reference.input_transitions.is_empty(),
            "{}",
            operator.label()
        );
        for transition in &reference.input_transitions {
            assert_ne!(transition.from, transition.to, "{}", operator.label());
            assert_ne!(
                transition.expected_output_from,
                transition.expected_output_to,
                "{} {}=>{}",
                operator.label(),
                transition.from.label(),
                transition.to.label()
            );
            assert_eq!(
                operator
                    .evaluate(&transition.from)
                    .expect("from input must be valid"),
                transition.expected_output_from
            );
            assert_eq!(
                operator
                    .evaluate(&transition.to)
                    .expect("to input must be valid"),
                transition.expected_output_to
            );
        }
    }
}

#[test]
fn unary_transformations_trace_compact_arcs_from_changed_inputs() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.compact_packet = synthetic_asymmetric_squaresistor_packet();
    let report = analyze_squarebit_native_operators(&packet).expect("report");

    let not_xy = report
        .operators
        .iter()
        .find(|reference| reference.operator == SquarebitNativeOperator::NotXy)
        .expect("NOT.XY reference");
    let not_vector = implementation(not_xy, OperatorImplementationKind::VectorSquaresistor);
    let not_transition = not_vector
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Unary {
                    input: SquaresistorState::S00,
                }
                && transition.input_to
                    == NativeOperatorInput::Unary {
                        input: SquaresistorState::S10,
                    }
        })
        .expect("NOT transition");
    assert_eq!(
        not_transition.compact_trace.source_transition,
        Some(
            SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10)
                .expect("valid transition")
        )
    );
    assert!(not_transition.x_delay.is_some());

    let swap = report
        .operators
        .iter()
        .find(|reference| reference.operator == SquarebitNativeOperator::Swap)
        .expect("SWAP reference");
    let swap_vector = implementation(swap, OperatorImplementationKind::VectorSquaresistor);
    let swap_transition = swap_vector
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Unary {
                    input: SquaresistorState::S00,
                }
                && transition.input_to
                    == NativeOperatorInput::Unary {
                        input: SquaresistorState::S10,
                    }
        })
        .expect("SWAP transition");
    assert_eq!(
        swap_transition.compact_trace.source_transition,
        Some(
            SquaresistorTransition::new(SquaresistorState::S00, SquaresistorState::S10)
                .expect("valid transition")
        )
    );
    assert!(swap_transition.x_delay.is_none());
    assert!(swap_transition.y_delay.is_some());
}

#[test]
fn only_changed_output_axes_report_vector_delays() {
    let and_xy = operator_reference(SquarebitNativeOperator::AndXy);
    let vector = implementation(and_xy, OperatorImplementationKind::VectorSquaresistor);
    let transition = vector
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Binary {
                    left: SquaresistorState::S00,
                    right: SquaresistorState::S00,
                }
                && transition.input_to
                    == NativeOperatorInput::Binary {
                        left: SquaresistorState::S11,
                        right: SquaresistorState::S10,
                    }
        })
        .expect("AND transition");
    assert_eq!(
        transition.expected_output_to,
        NativeOperatorOutput::Vector(SquaresistorState::S10)
    );
    assert!(transition.x_delay.is_some());
    assert!(transition.y_delay.is_none());
}

#[test]
fn mux_select_only_transitions_record_select_path_trace() {
    let mux = operator_reference(SquarebitNativeOperator::MuxXy);
    let vector = implementation(mux, OperatorImplementationKind::VectorSquaresistor);
    let transition = vector
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Mux {
                    when_zero: SquaresistorState::S00,
                    when_one: SquaresistorState::S11,
                    select: false,
                }
                && transition.input_to
                    == NativeOperatorInput::Mux {
                        when_zero: SquaresistorState::S00,
                        when_one: SquaresistorState::S11,
                        select: true,
                    }
        })
        .expect("MUX select-only transition");
    assert!(transition.x_delay.is_some());
    assert!(transition.y_delay.is_some());
    assert!(transition
        .compact_trace
        .note
        .contains("select-path coefficient"));
}

#[test]
fn matched_controls_and_required_negative_controls_are_present() {
    for operator in SquarebitNativeOperator::ALL {
        let reference = operator_reference(operator);
        for candidate in [
            OperatorImplementationKind::VectorSquaresistor,
            OperatorImplementationKind::IdealZeroCouplingVector,
            OperatorImplementationKind::ConventionalSeparateLanes,
            OperatorImplementationKind::ConventionalPacked,
            OperatorImplementationKind::ConventionalFactored,
            OperatorImplementationKind::NegativeNoAreaSharingVector,
            OperatorImplementationKind::NegativeDuplicatedSenseRouting,
            OperatorImplementationKind::NegativeRouteCoupledZeroDevice,
        ] {
            assert!(
                reference
                    .implementations
                    .iter()
                    .any(|current| current.candidate == candidate),
                "{} missing {}",
                operator.label(),
                candidate.label()
            );
        }
        if operator.declared_output_kind() == squarebit::SignalKind::Vector {
            assert!(
                reference
                    .implementations
                    .iter()
                    .any(|current| current.candidate
                        == OperatorImplementationKind::NegativeScalarDualGate),
                "{} missing scalar-collapse negative control",
                operator.label()
            );
        }
    }
    assert!(operator_reference(SquarebitNativeOperator::MuxXy)
        .implementations
        .iter()
        .any(|current| current.candidate
            == OperatorImplementationKind::NegativeThroughputClockRegression));
    assert!(operator_reference(SquarebitNativeOperator::Swap)
        .implementations
        .iter()
        .any(
            |current| current.candidate == OperatorImplementationKind::NegativeSwapRoutingDominated
        ));
}

#[test]
fn scalar_collapse_and_native_admission_fail_closed() {
    let reference = operator_reference(SquarebitNativeOperator::BufXy);
    let pareto_members = reference
        .nominal_pareto
        .frontier
        .iter()
        .chain(reference.nominal_pareto.dominated.iter())
        .copied()
        .collect::<Vec<_>>();
    let negative_scalar = implementation(
        reference,
        OperatorImplementationKind::NegativeScalarDualGate,
    );
    assert!(!negative_scalar.supports_declared_contract);
    assert!(matches!(
        negative_scalar.native_admission,
        NativeAdmission::Rejected { .. }
    ));
    assert!(!pareto_members.contains(&OperatorImplementationKind::NegativeScalarDualGate));
    assert!(negative_scalar.summary.output_load.x.is_none());
    assert!(negative_scalar.summary.output_load.y.is_none());
    assert!(negative_scalar.summary.output_load.scalar.is_some());
    for transition in &negative_scalar.transitions {
        assert!(matches!(
            transition.observed_output_from,
            NativeOperatorOutput::Scalar(_)
        ));
        assert!(matches!(
            transition.observed_output_to,
            NativeOperatorOutput::Scalar(_)
        ));
    }
}

#[test]
fn strongest_ordinary_baseline_is_selected_dynamically() {
    for operator in [
        SquarebitNativeOperator::BufXy,
        SquarebitNativeOperator::NotXy,
        SquarebitNativeOperator::AndXy,
        SquarebitNativeOperator::OrXy,
        SquarebitNativeOperator::FlipX,
        SquarebitNativeOperator::FlipY,
        SquarebitNativeOperator::Swap,
        SquarebitNativeOperator::RotR,
        SquarebitNativeOperator::RotL,
    ] {
        let reference = operator_reference(operator);
        let pareto_members = reference
            .nominal_pareto
            .frontier
            .iter()
            .chain(reference.nominal_pareto.dominated.iter())
            .copied()
            .collect::<Vec<_>>();
        assert_eq!(
            reference.baseline_candidate,
            OperatorImplementationKind::ConventionalFactored,
            "{} should keep the strongest ordinary baseline",
            operator.label()
        );
        assert!(pareto_members.contains(&reference.baseline_candidate));
    }
}

#[test]
fn route_coupled_zero_device_and_swap_negative_controls_change_costs() {
    let buf = operator_reference(SquarebitNativeOperator::BufXy);
    let ideal = implementation(buf, OperatorImplementationKind::IdealZeroCouplingVector);
    let route_coupled = implementation(
        buf,
        OperatorImplementationKind::NegativeRouteCoupledZeroDevice,
    );
    let pareto_members = buf
        .nominal_pareto
        .frontier
        .iter()
        .chain(buf.nominal_pareto.dominated.iter())
        .copied()
        .collect::<Vec<_>>();
    assert!(matches!(
        ideal.native_admission,
        NativeAdmission::Rejected { .. }
    ));
    assert!(matches!(
        route_coupled.native_admission,
        NativeAdmission::Rejected { .. }
    ));
    assert!(pareto_members.contains(&OperatorImplementationKind::IdealZeroCouplingVector));
    assert!(pareto_members.contains(&OperatorImplementationKind::NegativeRouteCoupledZeroDevice));
    assert!(
        route_coupled.summary.max_cross_disturbance.value()
            > ideal.summary.max_cross_disturbance.value()
    );
    assert!(approx_eq(
        ideal.summary.simultaneous_switching_penalty.value(),
        1.0
    ));

    let swap = operator_reference(SquarebitNativeOperator::Swap);
    let vector = implementation(swap, OperatorImplementationKind::VectorSquaresistor);
    let route_dominated = implementation(
        swap,
        OperatorImplementationKind::NegativeSwapRoutingDominated,
    );
    let swap_ideal = implementation(swap, OperatorImplementationKind::IdealZeroCouplingVector);
    let swap_route_coupled = implementation(
        swap,
        OperatorImplementationKind::NegativeRouteCoupledZeroDevice,
    );
    assert!(
        route_dominated.summary.route.total_length.meters()
            > vector.summary.route.total_length.meters()
    );
    assert!(route_dominated.summary.latency.seconds() >= vector.summary.latency.seconds());
    assert!(
        swap_route_coupled.summary.max_cross_disturbance.value()
            > swap_ideal.summary.max_cross_disturbance.value()
    );
}

#[test]
fn swap_output_load_energy_tracks_switched_output_axes() {
    let mut fixture = synthetic_squarebit_native_operator_packet();
    fixture.compact_packet.loads.drain_x_load_capacitance =
        Capacitance::try_from(0.030e-15).expect("x load");
    fixture.compact_packet.loads.drain_y_load_capacitance =
        Capacitance::try_from(0.300e-15).expect("y load");
    let report = analyze_squarebit_native_operators(&fixture).expect("report");
    let swap = report
        .operators
        .iter()
        .find(|reference| reference.operator == SquarebitNativeOperator::Swap)
        .expect("SWAP reference");
    let ordinary = implementation(swap, OperatorImplementationKind::ConventionalPacked);
    let y_output_change = ordinary
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Unary {
                    input: SquaresistorState::S00,
                }
                && transition.input_to
                    == NativeOperatorInput::Unary {
                        input: SquaresistorState::S10,
                    }
        })
        .expect("SWAP Y-axis output transition");
    let x_output_change = ordinary
        .transitions
        .iter()
        .find(|transition| {
            transition.input_from
                == NativeOperatorInput::Unary {
                    input: SquaresistorState::S00,
                }
                && transition.input_to
                    == NativeOperatorInput::Unary {
                        input: SquaresistorState::S01,
                    }
        })
        .expect("SWAP X-axis output transition");
    assert!(y_output_change.dynamic_energy.joules() > x_output_change.dynamic_energy.joules());
}

#[test]
fn mux_throughput_regression_control_separates_throughput_from_latency() {
    let mux = operator_reference(SquarebitNativeOperator::MuxXy);
    let baseline = implementation(mux, mux.baseline_candidate);
    let negative = implementation(
        mux,
        OperatorImplementationKind::NegativeThroughputClockRegression,
    );
    assert!(
        negative.summary.throughput_vectors_per_cycle.value()
            > baseline.summary.throughput_vectors_per_cycle.value()
    );
    assert!(negative.summary.latency.seconds() > baseline.summary.latency.seconds());
    assert!(negative.ratios.throughput_ratio.value() > 1.0);
    assert!(negative.ratios.latency_ratio.value() < 1.0);
}

#[test]
fn sweeps_are_monotonic_for_route_and_load_dimensions() {
    let buf = operator_reference(SquarebitNativeOperator::BufXy);
    let load_sweep = buf
        .sweeps
        .iter()
        .find(|current| current.dimension == SweepDimension::Load)
        .expect("load sweep");
    let first_load = load_sweep
        .points
        .first()
        .expect("at least one load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    let last_load = load_sweep
        .points
        .last()
        .expect("at least one load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    assert!(approx_ge(
        last_load.latency.seconds(),
        first_load.latency.seconds()
    ));

    let swap = operator_reference(SquarebitNativeOperator::Swap);
    let route_sweep = swap
        .sweeps
        .iter()
        .find(|current| current.dimension == SweepDimension::Route)
        .expect("route sweep");
    let first_route = route_sweep
        .points
        .first()
        .expect("at least one route point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    let last_route = route_sweep
        .points
        .last()
        .expect("at least one route point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    assert!(approx_ge(
        last_route.latency.seconds(),
        first_route.latency.seconds()
    ));
    assert!(approx_ge(
        last_route.area.square_meters(),
        first_route.area.square_meters()
    ));
}

#[test]
fn load_sweep_changes_latency_and_energy_for_vector_and_ordinary_candidates() {
    let buf = operator_reference(SquarebitNativeOperator::BufXy);
    let load_sweep = buf
        .sweeps
        .iter()
        .find(|current| current.dimension == SweepDimension::Load)
        .expect("load sweep");
    let first_vector = load_sweep
        .points
        .first()
        .expect("first load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    let last_vector = load_sweep
        .points
        .last()
        .expect("last load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::VectorSquaresistor)
        .expect("vector candidate");
    let first_factored = load_sweep
        .points
        .first()
        .expect("first load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::ConventionalFactored)
        .expect("factored candidate");
    let last_factored = load_sweep
        .points
        .last()
        .expect("last load point")
        .candidates
        .iter()
        .find(|current| current.candidate == OperatorImplementationKind::ConventionalFactored)
        .expect("factored candidate");
    assert!(last_vector.latency.seconds() > first_vector.latency.seconds());
    assert!(last_factored.latency.seconds() > first_factored.latency.seconds());
    assert!(last_factored.total_energy.joules() > first_factored.total_energy.joules());
}

#[test]
fn break_even_summaries_follow_each_sweep_direction() {
    for operator in SquarebitNativeOperator::ALL {
        let reference = operator_reference(operator);
        for sweep in &reference.sweeps {
            for summary in &sweep.break_even {
                let expected_boundary =
                    |predicate: fn(&squarebit::NativeSweepCandidatePoint) -> bool| {
                        let mut matches = sweep.points.iter().filter_map(|point| {
                            point
                                .candidates
                                .iter()
                                .find(|current| {
                                    current.candidate == summary.candidate && predicate(current)
                                })
                                .map(|_| point.factor)
                        });
                        match sweep.dimension {
                            SweepDimension::Drive => matches.next(),
                            SweepDimension::Coupling
                            | SweepDimension::Load
                            | SweepDimension::Route => matches.next_back(),
                        }
                    };
                assert!(
                    approx_option_ratio(
                        summary.latency_neutral_or_better,
                        expected_boundary(|current| current.ratios.latency_ratio.value() >= 1.0)
                    ),
                    "{} {} latency",
                    operator.label(),
                    sweep.dimension.label()
                );
                assert!(
                    approx_option_ratio(
                        summary.throughput_neutral_or_better,
                        expected_boundary(|current| current.ratios.throughput_ratio.value() >= 1.0)
                    ),
                    "{} {} throughput",
                    operator.label(),
                    sweep.dimension.label()
                );
                assert!(
                    approx_option_ratio(
                        summary.area_neutral_or_better,
                        expected_boundary(|current| current.ratios.area_ratio.value() <= 1.0)
                    ),
                    "{} {} area",
                    operator.label(),
                    sweep.dimension.label()
                );
                assert!(
                    approx_option_ratio(
                        summary.energy_neutral_or_better,
                        expected_boundary(|current| current.ratios.energy_ratio.value() <= 1.0)
                    ),
                    "{} {} energy",
                    operator.label(),
                    sweep.dimension.label()
                );
                assert!(
                    approx_option_ratio(
                        summary.frontier_entry,
                        expected_boundary(|current| current.frontier_member)
                    ),
                    "{} {} frontier",
                    operator.label(),
                    sweep.dimension.label()
                );
            }
        }
    }
}

#[test]
fn baseline_ratios_are_exact_and_dominated_negative_controls_stay_off_frontier() {
    for operator in SquarebitNativeOperator::ALL {
        let reference = operator_reference(operator);
        let baseline = implementation(reference, reference.baseline_candidate);
        assert!(
            approx_eq(baseline.ratios.latency_ratio.value(), 1.0),
            "{}",
            operator.label()
        );
        assert!(
            approx_eq(baseline.ratios.throughput_ratio.value(), 1.0),
            "{}",
            operator.label()
        );
        assert!(
            approx_eq(baseline.ratios.area_ratio.value(), 1.0),
            "{}",
            operator.label()
        );
        assert!(
            approx_eq(baseline.ratios.energy_ratio.value(), 1.0),
            "{}",
            operator.label()
        );
    }

    let and_xy = operator_reference(SquarebitNativeOperator::AndXy);
    assert!(!and_xy
        .nominal_pareto
        .frontier
        .contains(&OperatorImplementationKind::NegativeDuplicatedSenseRouting));
}

#[test]
fn conventional_networks_connect_both_scalar_input_lanes_consistently() {
    let and_xy = operator_reference(SquarebitNativeOperator::AndXy);
    let conventional = implementation(and_xy, OperatorImplementationKind::ConventionalFactored);
    let logic_core = conventional
        .network
        .instances
        .iter()
        .find(|instance| instance.name == "logic-core")
        .expect("logic core");
    for pin in ["a.x", "a.y", "b.x", "b.y"] {
        let lane = logic_core
            .pins
            .iter()
            .find(|current| current.name == pin)
            .expect("scalar lane pin");
        assert_eq!(lane.signal_kind, squarebit::SignalKind::Scalar);
        let net = conventional
            .network
            .nets
            .iter()
            .find(|current| current.name == lane.net)
            .expect("lane net");
        assert_eq!(net.signal_kind, squarebit::SignalKind::Scalar);
    }
}

#[test]
fn vector_candidates_charge_complementary_support_and_remain_admitted() {
    let buf = operator_reference(SquarebitNativeOperator::BufXy);
    let vector = implementation(buf, OperatorImplementationKind::VectorSquaresistor);
    let ideal = implementation(buf, OperatorImplementationKind::IdealZeroCouplingVector);
    let vector_logic_core = vector
        .network
        .instances
        .iter()
        .find(|instance| instance.name == "logic-core")
        .expect("vector logic core");
    let ideal_logic_core = ideal
        .network
        .instances
        .iter()
        .find(|instance| instance.name == "logic-core")
        .expect("ideal logic core");
    assert!(vector.supports_declared_contract);
    assert!(matches!(vector.native_admission, NativeAdmission::Admitted));
    assert!(vector_logic_core.conventional_transistors > 0);
    assert_eq!(
        vector_logic_core.conventional_transistors,
        ideal_logic_core.conventional_transistors
    );
    assert_eq!(
        vector.summary.counts.conventional_transistors,
        ideal.summary.counts.conventional_transistors
    );
}

#[test]
fn factored_routing_never_undercounts_cross_routes() {
    for operator in [
        SquarebitNativeOperator::Swap,
        SquarebitNativeOperator::RotR,
        SquarebitNativeOperator::RotL,
    ] {
        let reference = operator_reference(operator);
        let factored = implementation(reference, OperatorImplementationKind::ConventionalFactored);
        assert!(
            factored.summary.route.route_segments >= factored.summary.route.cross_route_segments,
            "{}",
            operator.label()
        );
        assert_eq!(
            u32::try_from(factored.network.routes.len()).expect("route count fits in u32"),
            factored.summary.route.route_segments,
            "{}",
            operator.label()
        );
    }
}

#[test]
fn vector_output_nets_retain_both_axis_loads() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.compact_packet.loads.drain_x_load_capacitance =
        squarebit::Capacitance::try_from(1.50e-15).expect("x load");
    packet.compact_packet.loads.drain_y_load_capacitance =
        squarebit::Capacitance::try_from(2.75e-15).expect("y load");
    let report = analyze_squarebit_native_operators(&packet).expect("report");
    let buf = report
        .operators
        .iter()
        .find(|reference| reference.operator == SquarebitNativeOperator::BufXy)
        .expect("BUF.XY reference");
    let vector = implementation(buf, OperatorImplementationKind::VectorSquaresistor);
    let output_net = vector
        .network
        .nets
        .iter()
        .find(|net| net.name == "port-q")
        .expect("output net");
    assert!(approx_eq(
        output_net.load_capacitance.farads(),
        packet
            .compact_packet
            .loads
            .drain_x_load_capacitance
            .farads()
    ));
    assert!(approx_eq(
        output_net
            .paired_load_capacitance
            .expect("paired Y load")
            .farads(),
        packet
            .compact_packet
            .loads
            .drain_y_load_capacitance
            .farads()
    ));
}

#[test]
fn duplicated_sense_routing_charges_both_scalar_classifiers() {
    let buf = operator_reference(SquarebitNativeOperator::BufXy);
    let duplicated = implementation(
        buf,
        OperatorImplementationKind::NegativeDuplicatedSenseRouting,
    );
    assert_eq!(duplicated.summary.counts.scalar_classifiers, 2);
    assert_eq!(
        duplicated
            .network
            .instances
            .iter()
            .filter(|instance| instance.name.starts_with("scalar-classifier-"))
            .count(),
        2
    );
    assert!(duplicated
        .network
        .instances
        .iter()
        .any(|instance| instance.name == "pack-q"));
    assert!(!duplicated
        .network
        .instances
        .iter()
        .any(|instance| instance.name == "vector-classifier"));
    let no_area_sharing =
        implementation(buf, OperatorImplementationKind::NegativeNoAreaSharingVector);
    assert!(duplicated.summary.area.square_meters() > no_area_sharing.summary.area.square_meters());
}

#[test]
fn ordinary_dynamic_energy_scales_with_counted_logic() {
    let xor_xy = operator_reference(SquarebitNativeOperator::XorXy);
    let separate = implementation(
        xor_xy,
        OperatorImplementationKind::ConventionalSeparateLanes,
    );
    let factored = implementation(xor_xy, OperatorImplementationKind::ConventionalFactored);
    assert!(separate.summary.dynamic_energy.joules() > factored.summary.dynamic_energy.joules());
}

#[test]
fn misclassified_compact_outputs_fail_closed() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.compact_packet.thresholds.axis_x = Current::try_from(1.0e-3).expect("x threshold");
    packet.compact_packet.thresholds.axis_y = Current::try_from(1.0e-3).expect("y threshold");
    let error = analyze_squarebit_native_operators(&packet).expect_err("must fail closed");
    assert!(matches!(
        error,
        SquarebitNativeOperatorError::InvalidTransitionLedger { .. }
    ));
}

#[test]
fn invalid_packets_fail_closed() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.profile_id.clear();
    let error = analyze_squarebit_native_operators(&packet).expect_err("must fail");
    assert!(matches!(
        error,
        SquarebitNativeOperatorError::InvalidPacket { .. }
    ));

    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.coefficients.vector_area_sharing_credit =
        squarebit::Ratio::try_from(-0.1).expect("finite negative ratio is constructible");
    let error = analyze_squarebit_native_operators(&packet).expect_err("must fail");
    assert!(matches!(
        error,
        SquarebitNativeOperatorError::InvalidUnit { .. }
    ));

    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.coefficients.output_vector_slew =
        squarebit::Time::try_from(-1.0e-12).expect("finite negative time is constructible");
    let error = analyze_squarebit_native_operators(&packet).expect_err("must fail");
    assert!(matches!(
        error,
        SquarebitNativeOperatorError::InvalidUnit { .. }
    ));
}

#[test]
fn compact_model_nonconvergence_propagates() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.compact_packet.solver.max_iterations = 1;
    let error = analyze_squarebit_native_operators(&packet).expect_err("must fail");
    assert!(matches!(
        error,
        SquarebitNativeOperatorError::CompactModel(_)
    ));
}

#[test]
fn serialization_is_deterministic_and_contains_provenance() {
    let first = serialize_squarebit_native_operator_report(report()).expect("serialize");
    let second = serialize_squarebit_native_operator_report(report()).expect("serialize");
    assert_eq!(first, second);
    assert!(first.contains("schema=squarebit-native-operators-v1"));
    assert!(first.contains("wave_id=WP-SQ-064"));
    assert!(first.contains("compact_wave_id=WP-SQ-062"));
    assert!(first.contains("compact_profile_id=synthetic-balanced"));
    assert!(first.contains("compact_packet_digest=fnv1a64:"));
    assert!(first.contains("packet_synthetic=true"));
    assert!(first.contains("coef_route_crossing_delay="));
    assert!(first.contains("coef_load_delay_coefficient="));
    assert!(first.contains("coef_select_path_delay="));
    assert!(first.contains("coef_vector_classifier_energy="));
    assert!(first.contains("coef_scalar_transistor_switch_energy="));
    assert!(first.contains("coef_vector_classifier_leakage_power="));
    assert!(first.contains("coef_route_leakage_power="));
    assert!(first.contains("coef_drive_delay_sensitivity="));
    assert!(first.contains("coef_select_input_capacitance="));
    assert!(first.contains("coef_select_path_energy="));
    let route_line = first
        .lines()
        .find(|line| line.starts_with("route:"))
        .expect("route line");
    assert!(route_line.split(':').count() >= 9);
}

#[test]
fn compact_packet_digest_changes_when_compact_inputs_change() {
    let base = serialize_squarebit_native_operator_report(report()).expect("serialize");
    let base_digest = base
        .lines()
        .find(|line| line.starts_with("compact_packet_digest="))
        .expect("base digest line")
        .to_owned();
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.compact_packet.loads.drain_y_load_capacitance =
        squarebit::Capacitance::try_from(3.10e-15).expect("constructible load");
    let updated = analyze_squarebit_native_operators(&packet).expect("updated report");
    let updated_text = serialize_squarebit_native_operator_report(&updated).expect("serialize");
    let updated_digest = updated_text
        .lines()
        .find(|line| line.starts_with("compact_packet_digest="))
        .expect("updated digest line")
        .to_owned();
    assert_ne!(base_digest, updated_digest);
}

#[test]
fn packet_profile_id_is_escaped_in_report_header() {
    let mut packet = synthetic_squarebit_native_operator_packet();
    packet.profile_id = "custom]\npacket".to_owned();
    let report = analyze_squarebit_native_operators(&packet).expect("report");
    let text = serialize_squarebit_native_operator_report(&report).expect("serialize");
    assert!(text.contains("[packet=custom\\]\\npacket]"));
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("[packet="))
            .count(),
        1
    );
}

#[test]
fn cmp_and_mux_semantics_retain_typed_domains() {
    let cmp = SquarebitNativeOperator::CmpXy;
    assert_eq!(
        cmp.evaluate(&NativeOperatorInput::Binary {
            left: squarebit::SquaresistorState::S10,
            right: squarebit::SquaresistorState::S10,
        })
        .expect("typed compare"),
        NativeOperatorOutput::Scalar(true)
    );
    let mux = SquarebitNativeOperator::MuxXy;
    assert_eq!(
        mux.evaluate(&NativeOperatorInput::Mux {
            when_zero: squarebit::SquaresistorState::S01,
            when_one: squarebit::SquaresistorState::S10,
            select: true,
        })
        .expect("typed mux"),
        NativeOperatorOutput::Vector(squarebit::SquaresistorState::S10)
    );
}
