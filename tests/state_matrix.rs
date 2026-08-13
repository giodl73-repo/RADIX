use squarebit::{
    DimBit, ItemRelation, StateConstraint, StateMatrix, StateMatrixError, StateTransition,
    StateTransitionOutcome,
};

fn state<const DIMENSIONS: usize>(value: u128) -> DimBit<DIMENSIONS> {
    DimBit::new(value).expect("test state fits its dimensions")
}

fn rule<const DIMENSIONS: usize>(
    must_be_one: u128,
    must_be_zero: u128,
    set: u128,
    clear: u128,
    toggle: u128,
) -> StateTransition<DIMENSIONS> {
    StateTransition::new(
        state(must_be_one),
        state(must_be_zero),
        state(set),
        state(clear),
        state(toggle),
    )
    .expect("test transition is valid")
}

fn allow_all<const DIMENSIONS: usize>() -> StateConstraint<DIMENSIONS> {
    StateConstraint::allow_all()
}

#[test]
fn row_scalar_and_plane_lowerings_round_trip_exhaustively() {
    for packed in 0_u16..(1 << 12) {
        let scalar = std::array::from_fn(|item| {
            std::array::from_fn(|dimension| packed & (1 << (item * 3 + dimension)) != 0)
        });
        let from_scalar = StateMatrix::<4, 3>::from_scalar_table(scalar).unwrap();
        let planes = from_scalar.planes();
        let from_planes = StateMatrix::from_planes(planes).unwrap();
        let from_rows = StateMatrix::new(*from_scalar.rows()).unwrap();

        assert_eq!(from_scalar.scalar_table(), scalar);
        assert_eq!(from_planes, from_scalar);
        assert_eq!(from_rows, from_scalar);
        assert_eq!(from_scalar.capacity_bits(), 12);
    }
}

#[test]
fn invalid_shapes_addresses_and_dimensions_are_rejected() {
    assert!(matches!(
        StateMatrix::<0, 2>::new([]),
        Err(StateMatrixError::UnsupportedItems { .. })
    ));
    assert!(matches!(
        StateMatrix::<1, 0>::from_scalar_table([[]]),
        Err(StateMatrixError::UnsupportedDimensions { .. })
    ));
    assert!(matches!(
        ItemRelation::<0>::new([]),
        Err(StateMatrixError::UnsupportedItems { .. })
    ));

    let matrix = StateMatrix::<2, 2>::new([state(0), state(3)]).unwrap();
    assert!(matches!(
        matrix.row(2),
        Err(StateMatrixError::ItemOutOfRange { .. })
    ));
    assert!(matches!(
        matrix.plane(2),
        Err(StateMatrixError::DimensionOutOfRange { .. })
    ));
}

#[test]
fn transition_construction_rejects_ambiguous_rules() {
    assert!(matches!(
        StateTransition::new(state::<3>(1), state(1), state(0), state(0), state(0)),
        Err(StateMatrixError::ContradictoryGuards)
    ));
    assert!(matches!(
        StateTransition::new(state::<3>(0), state(0), state(4), state(4), state(0)),
        Err(StateMatrixError::OverlappingEffects)
    ));
    assert!(matches!(
        StateTransition::new(state::<3>(0), state(0), state(2), state(0), state(2)),
        Err(StateMatrixError::OverlappingEffects)
    ));
    assert!(matches!(
        StateConstraint::required_masks(state::<3>(1), state(1)),
        Err(StateMatrixError::ContradictoryConstraint)
    ));
}

#[test]
fn guarded_transition_outcomes_are_explicit_and_non_mutating_on_failure() {
    let transition = rule::<3>(0b001, 0b010, 0b100, 0, 0);
    let unrestricted = allow_all();

    let mut applied = StateMatrix::new([state(0b001)]).unwrap();
    let trace = applied.transition(0, transition, &unrestricted).unwrap();
    assert_eq!(
        trace.outcome,
        StateTransitionOutcome::Applied {
            before: state(0b001),
            after: state(0b101)
        }
    );
    assert_eq!(applied.row(0).unwrap(), state(0b101));

    let mut mismatch = StateMatrix::new([state(0b011)]).unwrap();
    let before = mismatch;
    let trace = mismatch.transition(0, transition, &unrestricted).unwrap();
    assert!(matches!(
        trace.outcome,
        StateTransitionOutcome::GuardMismatch { .. }
    ));
    assert_eq!(mismatch, before);

    let mut constrained = StateMatrix::new([state(0b001)]).unwrap();
    let before = constrained;
    let allowed = StateConstraint::allowed_states(vec![state(0b001)]);
    let trace = constrained.transition(0, transition, &allowed).unwrap();
    assert_eq!(
        trace.outcome,
        StateTransitionOutcome::ConstraintViolation {
            before: state(0b001),
            candidate: state(0b101)
        }
    );
    assert_eq!(constrained, before);
}

#[test]
fn transition_semantics_and_failed_preservation_hold_for_every_three_bit_state() {
    let transition = rule::<3>(0b001, 0b010, 0b100, 0, 0);
    let allowed = StateConstraint::allowed_states((0_u128..7).map(state).collect());
    for value in 0_u128..8 {
        let mut matrix = StateMatrix::new([state(value)]).unwrap();
        let before = matrix;
        let trace = matrix.transition(0, transition, &allowed).unwrap();
        let guard_matches = value & 0b001 != 0 && value & 0b010 == 0;
        let candidate = value | 0b100;
        if guard_matches && candidate != 0b111 {
            assert_eq!(matrix.row(0).unwrap().value(), candidate);
            assert!(matches!(
                trace.outcome,
                StateTransitionOutcome::Applied { .. }
            ));
        } else {
            assert_eq!(matrix, before);
            assert!(!matches!(
                trace.outcome,
                StateTransitionOutcome::Applied { .. }
            ));
        }
    }
}

#[test]
fn snapshot_round_uses_selection_and_item_specific_constraints() {
    let matrix = StateMatrix::<3, 2>::new([state(0), state(1), state(2)]).unwrap();
    let constraints = [
        allow_all(),
        allow_all(),
        StateConstraint::allowed_states(vec![state(2)]),
    ];
    let trace = matrix.transition_snapshot([true, false, true], rule(0, 0, 0, 0, 1), &constraints);

    assert_eq!(*trace.state.rows(), [state(1), state(1), state(2)]);
    assert!(matches!(
        trace.outcomes[0],
        StateTransitionOutcome::Applied { .. }
    ));
    assert!(matches!(
        trace.outcomes[1],
        StateTransitionOutcome::NotSelected { .. }
    ));
    assert!(matches!(
        trace.outcomes[2],
        StateTransitionOutcome::ConstraintViolation { .. }
    ));
    assert_eq!(trace.cost.snapshot_bits, 6);
    assert_eq!(trace.cost.row_reads, 2);
    assert_eq!(trace.cost.row_writes, 1);
}

#[test]
fn all_control_views_produce_the_same_transition_round() {
    let scalar = [
        [true, false, false],
        [false, true, false],
        [true, true, false],
        [false, false, true],
    ];
    let row_model = StateMatrix::<4, 3>::from_scalar_table(scalar).unwrap();
    let plane_model = StateMatrix::from_planes(row_model.planes()).unwrap();
    let scalar_model = StateMatrix::from_scalar_table(row_model.scalar_table()).unwrap();
    let transition = rule(0b001, 0, 0b100, 0b001, 0);
    let selected = [true, true, true, false];
    let constraints = std::array::from_fn(|_| allow_all());

    let row_result = row_model.transition_snapshot(selected, transition, &constraints);
    let plane_result = plane_model.transition_snapshot(selected, transition, &constraints);
    let scalar_result = scalar_model.transition_snapshot(selected, transition, &constraints);

    assert_eq!(row_result, plane_result);
    assert_eq!(row_result, scalar_result);
}

#[test]
fn plane_projection_reduction_and_relation_direction_are_explicit() {
    let matrix = StateMatrix::<4, 2>::new([state(1), state(3), state(0), state(2)]).unwrap();
    assert_eq!(matrix.plane(0).unwrap(), [true, true, false, false]);
    assert_eq!(matrix.plane(1).unwrap(), [false, true, false, true]);
    assert_eq!(
        matrix.summarize_plane(0).unwrap(),
        squarebit::StatePlaneSummary {
            any: true,
            all: false,
            population: 2
        }
    );

    let relation = ItemRelation::new([
        [false, true, false, false],
        [false, false, true, false],
        [false, false, false, true],
        [false, false, false, false],
    ])
    .unwrap();
    let (image, examined) = relation.existential_image([true, false, false, false]);
    assert_eq!(image, [false, true, false, false]);
    assert_eq!(examined, 16);
}

#[test]
fn snapshot_and_in_place_propagation_intentionally_diverge() {
    let relation = ItemRelation::new([
        [true, true, false],
        [false, true, true],
        [false, false, true],
    ])
    .unwrap();
    let initial = StateMatrix::<3, 2>::new([state(1), state(0), state(0)]).unwrap();

    let snapshot = initial.propagate_snapshot(&relation, 0, 0).unwrap();
    assert_eq!(snapshot.state.plane(0).unwrap(), [true, true, false]);

    let mut forward = initial;
    forward
        .propagate_in_place(&relation, 0, 0, [0, 1, 2])
        .unwrap();
    assert_eq!(forward.plane(0).unwrap(), [true, true, true]);

    let mut reverse = initial;
    reverse
        .propagate_in_place(&relation, 0, 0, [2, 1, 0])
        .unwrap();
    assert_eq!(reverse, snapshot.state);
}

#[test]
fn invalid_in_place_schedule_is_rejected_before_mutation() {
    let relation =
        ItemRelation::new([[true, true, false], [false, true, true], [false; 3]]).unwrap();
    let mut matrix = StateMatrix::<3, 2>::new([state(1), state(0), state(0)]).unwrap();
    let before = matrix;

    assert!(matches!(
        matrix.propagate_in_place(&relation, 0, 0, [0, 0, 2]),
        Err(StateMatrixError::DuplicateScheduleItem { item: 0 })
    ));
    assert_eq!(matrix, before);

    assert!(matches!(
        matrix.propagate_in_place(&relation, 0, 0, [0, 1, 3]),
        Err(StateMatrixError::ItemOutOfRange { item: 3, .. })
    ));
    assert_eq!(matrix, before);
}
